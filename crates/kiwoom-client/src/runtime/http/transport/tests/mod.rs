//! 로컬 서버로 확인하는 키움 HTTP 정책

mod authentication;
mod limits;
mod server;

use std::{
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use chrono::FixedOffset;
use kelson_http_client::Token;
use kelson_time::testkit::FakeClock;
use kiwoom_core::Secret;
use kiwoom_domain::{
    accounts::{Ka00001Request, Kt00018Request},
    auth::{RevokeRequest, TokenRequest},
    orders::Kt10000Request,
};
use serde_json::{Value, json};
use server::{Server, ok, reply};
use tokio::time;

use super::*;
use crate::runtime::{
    auth::CompactExpiryWithOffset,
    http::{Client, ClientOptions, WritePolicy},
};

fn fixed() -> HttpAuth {
    HttpAuth::Fixed(Secret::new("offline-http-token".into()))
}

fn fast() -> HttpOptions {
    HttpOptions {
        min_request_interval: Duration::ZERO,
        ..Default::default()
    }
}

fn order() -> Kt10000Request {
    serde_json::from_value(json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","ord_uv":"100","cond_uv":"50"})).unwrap()
}

fn credentials() -> TokenRequest {
    TokenRequest::new(
        Secret::new("test-appkey".into()),
        Secret::new("test-secret".into()),
    )
}

fn automatic() -> HttpAuth {
    HttpAuth::Credentials {
        request: credentials(),
        expiry: Arc::new(CompactExpiryWithOffset::new(
            FixedOffset::east_opt(0).unwrap(),
        )),
    }
}

fn issued(token: &str) -> String {
    reply(200, "", &json!({"return_code":0, "token_type":"Bearer","token":token,"expires_dt":"20990101000000"}).to_string())
}

#[test]
fn http_defaults_and_bounds() {
    let defaults = HttpOptions::default();
    assert_eq!(defaults.max_read_retries, 2);
    assert_eq!(defaults.min_request_interval, Duration::from_millis(200));
    assert!(defaults.published_rate_limits);
    for (retries, interval, valid) in [(5, 60, true), (6, 0, false), (0, 61, false)] {
        let options = HttpOptions {
            max_read_retries: retries,
            min_request_interval: Duration::from_secs(interval),
            ..fast()
        };
        assert_eq!(
            HttpTransport::build(
                "http://127.0.0.1",
                fixed(),
                options,
                SystemClock,
                tls::client_config().unwrap()
            )
            .is_ok(),
            valid
        );
    }
}

#[tokio::test]
async fn headers_and_json_reach_the_registered_path() {
    let mut server = Server::start([reply(200, "Cont-Yn: N\r\n", r#"{"return_code":0}"#)]).await;
    let http = server.transport(fixed(), fast(), SystemClock);
    assert!(http.token_source().is_none());
    let body = json!({"tp":"0"});
    let mut request = HttpRequest::read_only("/api/us/acnt", "ust21100", body.clone());
    request.continuation = Some("offline-cursor".into());
    let response = http.execute(request).await.unwrap();
    assert_eq!(response.status, 200);
    assert_eq!(response.headers["cont-yn"], "N");
    assert_eq!(response.body["return_code"], 0);
    let raw = server.next().await;
    let (header, sent) = raw.split_once("\r\n\r\n").unwrap();
    let header = header.to_ascii_lowercase();
    assert!(header.starts_with("post /api/us/acnt http/1.1"));
    assert!(header.contains("api-id: ust21100"));
    assert!(header.contains("authorization: bearer offline-http-token"));
    assert!(header.contains("cont-yn: y"));
    assert!(header.contains("next-key: offline-cursor"));
    assert!(header.contains("content-type: application/json;charset=utf-8"));
    assert!(header.contains(concat!(
        "user-agent: kiwoom-client/",
        env!("CARGO_PKG_VERSION"),
        "\r\n"
    )));
    assert_eq!(serde_json::from_str::<Value>(sent).unwrap(), body);
}

#[tokio::test]
async fn no_issuance_before_write_permission_validation_and_polling() {
    let mut server = Server::start([]).await;
    let http = server.transport(automatic(), fast(), SystemClock);
    for (path, id) in [("/api/us/acnt", "kt10000"), ("/api/dostk/ordr", "unknown")] {
        assert!(matches!(
            http.execute(HttpRequest::read_only(path, id, json!({})))
                .await,
            Err(ClientError::UnsupportedApi)
        ));
    }
    assert!(matches!(
        http.execute(HttpRequest::read_only(
            "/api/dostk/ordr",
            "kt10000",
            json!({})
        ))
        .await,
        Err(ClientError::WritesDisabled)
    ));
    let denied = Client::new(http, ClientOptions::default()).unwrap();
    let mut invalid = order();
    invalid.ord_qty = "1.5".into();
    for request in [order(), invalid.clone()] {
        assert!(matches!(
            denied.kt10000(&request).await,
            Err(ClientError::WritesDisabled)
        ));
    }
    let client = server.client(automatic());
    assert!(matches!(
        client.kt10000(&invalid).await,
        Err(ClientError::InvalidRequest(_))
    ));
    drop(client.kt10000(&order()));
    server.no_more();
}

#[tokio::test]
async fn cloned_order_is_rejected_before_a_second_submission() {
    struct RetryOnUnavailable(HttpTransport);

    #[async_trait]
    impl Transport for RetryOnUnavailable {
        async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError> {
            let retry = request.clone();
            let response = self.0.execute(request).await?;
            if response.status == 503 {
                return self.0.execute(retry).await;
            }
            Ok(response)
        }
    }

    let mut server = Server::start([reply(503, "", ""), ok()]).await;
    let client = Client::new(
        RetryOnUnavailable(server.transport(fixed(), fast(), SystemClock)),
        ClientOptions {
            writes: WritePolicy::ExplicitOptIn,
            ..Default::default()
        },
    )
    .unwrap();

    assert!(matches!(
        client.kt10000(&order()).await,
        Err(ClientError::WritesDisabled)
    ));
    assert!(server.next().await.contains("api-id: kt10000"));
    server.no_more();
}

#[tokio::test]
async fn financial_and_oauth_are_sent_once() {
    for (refusal, expected) in [
        (reply(401, "", ""), 401),
        (reply(429, "Retry-After: 0\r\n", ""), 429),
        (reply(503, "Retry-After: 0\r\n", ""), 503),
        (reply(200, "", r#"{"return_code":8005}"#), 8005),
        (
            reply(200, "Retry-After: 0\r\n", r#"{"return_code":1701}"#),
            429,
        ),
        (String::new(), 0),
    ] {
        for id in ["kt10000", "au10001", "au10002"] {
            let mut server = Server::start([refusal.clone(), ok()]).await;
            let issues = Arc::new(AtomicUsize::new(0));
            let counter = issues.clone();
            let source = TokenSource::builder(move |_| {
                counter.fetch_add(1, Ordering::SeqCst);
                async { Ok(Token::new("synthetic".try_into()?)) }
            })
            .build();
            let client = server.client(HttpAuth::Source(source));
            let error = match id {
                "kt10000" => client.kt10000(&order()).await.unwrap_err(),
                "au10001" => client.token(&credentials()).await.unwrap_err(),
                _ => client
                    .revoke(&RevokeRequest::new(
                        Secret::new("test-appkey".into()),
                        Secret::new("test-secret".into()),
                        Secret::new("old".into()),
                    ))
                    .await
                    .unwrap_err(),
            };
            let correct = match expected {
                0 => matches!(error, ClientError::Transport),
                8005 => matches!(
                    error,
                    ClientError::Api {
                        return_code: 8005,
                        detail_code: None
                    }
                ),
                status => {
                    matches!(error, ClientError::Http { status: actual, .. } if actual == status)
                },
            };
            assert!(correct, "{id} 기대 오류 {expected}, 실제 {error:?}");
            assert_eq!(
                issues.load(Ordering::SeqCst),
                usize::from(id == "kt10000"),
                "{id}"
            );
            let raw = server.next().await;
            assert!(raw.contains(&format!("api-id: {id}")));
            assert_eq!(raw.contains("authorization:"), id == "kt10000");
            server.no_more();
        }
    }
}

#[tokio::test]
async fn control_headers_are_checked_before_replay() {
    let mut invalid = vec!["Api-Id: wrong".to_owned()];
    for name in ["api-id", "next-key", "cont-yn", "retry-after"] {
        invalid.extend([
            format!("{name}: x\r\n{name}: y"),
            format!("{name}: a\tb"),
            format!("{name}: é"),
        ]);
    }
    for (status, code) in [(429, 0), (503, 0), (200, 1700), (200, 8005)] {
        let body = json!({"return_code":code}).to_string();
        for bad in &invalid {
            let mut server =
                Server::start([issued("first"), reply(status, &format!("{bad}\r\n"), &body)]).await;
            let result = server.client(automatic()).ka00001(&Ka00001Request {}).await;
            assert!(
                matches!(result, Err(ClientError::Protocol(_))),
                "{status} {code} {bad} {result:?}"
            );
            assert!(server.next().await.contains("au10001"));
            assert!(server.next().await.contains("ka00001"));
            server.no_more();
        }
    }
    let server = Server::start([reply(200, "Api-Id: wrong\r\n", r#"{"return_code":0}"#)]).await;
    assert!(matches!(
        server.client(fixed()).ka00001(&Ka00001Request {}).await,
        Err(ClientError::Protocol("response API identifier mismatch"))
    ));
}

#[tokio::test]
async fn bad_success_responses_are_terminal() {
    for (raw, protocol) in [
        (reply(200, "", "not JSON"), true),
        (
            reply(
                200,
                "Content-Type: text/event-stream; charset=utf-8\r\n",
                "data",
            ),
            true,
        ),
        (reply(200, "", r#"{"return_code":"0"}"#), true),
        (
            "HTTP/1.1 200 OK\r\nContent-Length: 40\r\n\r\n{}".into(),
            false,
        ),
        (reply(200, "", &" ".repeat(8 * 1024 * 1024 + 1)), false),
    ] {
        let mut server = Server::start([raw]).await;
        let error = server
            .client(fixed())
            .ka00001(&Ka00001Request {})
            .await
            .unwrap_err();
        if protocol {
            assert!(matches!(error, ClientError::Protocol(_)));
        } else {
            assert!(matches!(error, ClientError::Transport));
        }
        server.next().await;
        server.no_more();
    }
}

#[tokio::test]
async fn read_retries_connection_loss_and_reports_last_http_status() {
    let mut server =
        Server::start([String::new(), reply(429, "Retry-After: 0\r\n", ""), ok()]).await;
    let pages = server
        .client(fixed())
        .ka00001(&Ka00001Request {})
        .await
        .unwrap();
    assert_eq!(pages.len(), 1);
    for _ in 0..3 {
        assert!(server.next().await.contains("ka00001"));
    }
    for statuses in [[502, 504, 503], [503, 502, 504]] {
        let mut server = Server::start(
            statuses.map(|status| reply(status, "Retry-After: 0\r\n", "sensitive broker body")),
        )
        .await;
        let error = server
            .client(fixed())
            .ka00001(&Ka00001Request {})
            .await
            .unwrap_err();
        assert!(matches!(error, ClientError::Http{status,..} if status == statuses[2]));
        assert!(!error.to_string().contains("sensitive"));
        for _ in 0..3 {
            server.next().await;
        }
        server.no_more();
    }
}

#[tokio::test]
async fn redirects_and_error_status_with_retry_after_are_retained() {
    let oversized = json!({"return_code":8005,"message":"a".repeat(64 * 1024)}).to_string();
    for (raw, expected) in [
        (
            reply(307, "Location: /other\r\n", r#"{"return_code":8005}"#),
            (307, None),
        ),
        (reply(403, "", r#"{"return_code":0}"#), (403, None)),
        (reply(429, "Retry-After: +1\r\n", ""), (429, None)),
        (reply(429, "Retry-After: 120\r\n", ""), (429, Some(120))),
        (
            reply(503, "Retry-After: 120\r\n", r#"{"return_code":8005}"#),
            (503, Some(120)),
        ),
        (reply(400, "", "not JSON"), (400, None)),
        (reply(403, "", &oversized), (403, None)),
        (
            "HTTP/1.1 429 Slow\r\nRetry-After: 120\r\nContent-Length: 40\r\n\r\nx".into(),
            (429, Some(120)),
        ),
    ] {
        let mut server = Server::start([raw, ok()]).await;
        let error = server
            .client(fixed())
            .ka00001(&Ka00001Request {})
            .await
            .unwrap_err();
        assert!(
            matches!(error,ClientError::Http{status,retry_after} if (status,retry_after)==expected),
            "{error:?}"
        );
        server.next().await;
        server.no_more();
    }
}
