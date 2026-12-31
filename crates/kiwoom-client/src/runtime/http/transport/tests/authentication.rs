use std::{io::ErrorKind, pin::pin};

use rustls::crypto::CryptoProvider;
use tokio::{io::AsyncWriteExt, net::TcpListener};

use super::*;
use crate::runtime::tls::tests::{OTHER_SERVER, SERVER, tls_acceptor, trusted};

#[tokio::test]
async fn renewable_reads_refresh_once_and_keep_the_second_token() {
    for refusal in [
        reply(401, "", ""),
        reply(200, "", r#"{"return_code":8005}"#),
        reply(
            201,
            "",
            r#"{"return_code":-1,"return_msg":"오류 [8005:detail]"}"#,
        ),
        reply(200, "", r#"{"return_code":1,"return_msg":"CODE=8005"}"#),
    ] {
        let mut server = Server::start([
            issued("first"),
            refusal,
            issued("second"),
            reply(401, "", ""),
            ok(),
        ])
        .await;
        let client = server.client(automatic());
        let error = client.ka00001(&Ka00001Request {}).await.unwrap_err();
        assert!(matches!(error, ClientError::Http { status: 401, .. }));
        let grant = server.next().await;
        assert!(!grant.contains("authorization:"));
        assert!(grant.contains("au10001"));
        let body: Value = serde_json::from_str(grant.split_once("\r\n\r\n").unwrap().1).unwrap();
        assert_eq!(
            body,
            json!({"grant_type":"client_credentials","appkey":"test-appkey","secretkey":"test-secret"})
        );
        let first = server.next().await;
        assert!(first.contains("authorization: Bearer first"));
        assert_eq!(server.next().await, grant);
        let second = server.next().await;
        assert_eq!(first.replace("Bearer first", "Bearer second"), second);
        server.no_more();
        client.ka00001(&Ka00001Request {}).await.unwrap();
        assert_eq!(server.next().await, second);
        server.no_more();
    }
}

#[tokio::test]
async fn other_codes_do_not_renew_or_expose_messages() {
    for (code, expected) in [
        (8010, Some(8010)),
        (8031, Some(8031)),
        (8103, Some(8103)),
        (80050, None),
    ] {
        for (status, outer, message, detail) in [
            (200, code, "secret".to_owned(), None),
            (200, 1, format!("secret CODE={code}"), expected),
            (403, -1, format!("secret [{code}:x]"), expected),
            (200, -1, "secret NOTCODE=8005 CODE=8005a".into(), None),
        ] {
            let body = json!({"return_code":outer,"return_msg":message});
            let mut server =
                Server::start([issued("first"), reply(status, "", &body.to_string()), ok()]).await;
            let client = server.client(automatic());
            let error = client.ka00001(&Ka00001Request {}).await.unwrap_err();
            assert!(
                matches!(error,ClientError::Api{return_code,detail_code} if return_code==outer && detail_code==detail),
                "{error:?}"
            );
            assert!(!format!("{error:?} {error}").contains("secret"));
            client.ka00001(&Ka00001Request {}).await.unwrap();
            assert!(server.next().await.contains("au10001"));
            for _ in 0..2 {
                assert!(server.next().await.contains("Bearer first"));
            }
            server.no_more();
        }
    }
}

#[tokio::test]
async fn only_success_status_and_nonzero_code_can_trigger_body_replay() {
    for body in [
        r#"{"return_code":1700}"#,
        r#"{"return_code":-1,"return_msg":"[1701:busy]"}"#,
        r#"{"return_code":1,"return_msg":"CODE=1702"}"#,
    ] {
        let mut server = Server::start([reply(200, "Retry-After: 0\r\n", body), ok()]).await;
        server
            .client(fixed())
            .ka00001(&Ka00001Request {})
            .await
            .unwrap();
        assert_eq!(server.next().await, server.next().await);
        server.no_more();
    }
    let mut server = Server::start([
        reply(401, "", ""),
        reply(403, "", r#"{"return_code":1700}"#),
        reply(200, "", r#"{"return_code":0,"return_msg":"CODE=8005"}"#),
    ])
    .await;
    let client = server.client(fixed());
    assert!(matches!(
        client.ka00001(&Ka00001Request {}).await,
        Err(ClientError::Http { status: 401, .. })
    ));
    assert!(matches!(
        client.ka00001(&Ka00001Request {}).await,
        Err(ClientError::Api {
            return_code: 1700,
            detail_code: None
        })
    ));
    client.ka00001(&Ka00001Request {}).await.unwrap();
    for _ in 0..3 {
        server.next().await;
    }
    server.no_more();
}

#[test]
fn invalid_fixed_tokens_are_rejected_without_exposing_the_value() {
    for raw in ["", "   ", "private\nvalue", "비공개"] {
        let result = HttpTransport::build(
            "http://127.0.0.1",
            HttpAuth::Fixed(Secret::new(raw.into())),
            fast(),
            SystemClock,
            tls::client_config().unwrap(),
        );
        assert!(matches!(
            result,
            Err(ClientError::InvalidRequest("invalid bearer token"))
        ));
    }
}

#[tokio::test]
async fn invalid_issuance_never_reaches_a_resource() {
    for invalid in [
        issued("  "),
        issued("private").replace("Bearer", "bad"),
        issued("private").replace("20990101000000", "not-valid"),
        issued("private").replace("20990101000000", "19700101000000"),
        issued("private").replace("20990101000000", "15000101000000"),
        issued("private").replace("20990101000000", "19700101000001"),
        reply(503, "", "private"),
    ] {
        let mut server = Server::start([invalid]).await;
        let auth = automatic();
        let mut debug = format!("{auth:?}");
        let http = server.transport(auth, fast(), FakeClock::new());
        let client = Client::new(
            http,
            ClientOptions {
                writes: WritePolicy::ExplicitOptIn,
                ..Default::default()
            },
        )
        .unwrap();
        let read = client.ka00001(&Ka00001Request {}).await.unwrap_err();
        let write = client.kt10000(&order()).await.unwrap_err();
        debug.push_str(&format!("{client:?} {read} {read:?} {write} {write:?}"));
        for error in [read, write] {
            assert!(matches!(
                error,
                ClientError::Protocol("token acquisition failed")
            ));
        }
        for secret in ["test-appkey", "test-secret", "private"] {
            assert!(!debug.contains(secret));
        }
        assert!(server.next().await.contains("au10001"));
        server.no_more();
    }
}

#[tokio::test]
async fn retry_after_defers_issuance_beyond_the_shared_failure() {
    let clock = FakeClock::new();
    let mut server = Server::start([
        reply(429, "Retry-After: 90\r\n", "busy"),
        issued("fresh"),
        ok(),
    ])
    .await;
    let http = server.transport(automatic(), fast(), clock.clone());
    let source = http.token_source().unwrap();
    let client = Client::new(http, ClientOptions::default()).unwrap();
    assert!(source.token().await.is_err());
    assert!(server.next().await.contains("au10001"));
    clock.advance(Duration::from_secs(89)).unwrap();
    assert!(client.ka00001(&Ka00001Request {}).await.is_err());
    server.no_more();
    clock.advance(Duration::from_secs(1)).unwrap();
    client.ka00001(&Ka00001Request {}).await.unwrap();
    assert!(server.next().await.contains("au10001"));
    assert!(server.next().await.contains("Bearer fresh"));
    server.no_more();
}

#[tokio::test]
async fn cancelling_an_order_during_issuance_or_submission_does_not_resubmit() {
    for issuing in [true, false] {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let auth = if issuing { automatic() } else { fixed() };
        let http = HttpTransport::build(
            &base,
            auth,
            fast(),
            SystemClock,
            tls::client_config().unwrap(),
        )
        .unwrap();
        let source = http.token_source();
        let client = Client::new(
            http,
            ClientOptions {
                writes: WritePolicy::ExplicitOptIn,
                ..Default::default()
            },
        )
        .unwrap();
        let order = order();
        let (mut socket, request) = {
            let accept = async {
                let (mut socket, _) = listener.accept().await.unwrap();
                let request = server::read_request(&mut socket).await;
                (socket, request)
            };
            tokio::select! {
                result = time::timeout(Duration::from_secs(5),accept) => result.unwrap(),
                result = client.kt10000(&order) => panic!("{result:?}"),
            }
        };
        if let Some(source) = source {
            assert!(request.contains("au10001"));
            socket
                .write_all(issued("continued").as_bytes())
                .await
                .unwrap();
            drop(socket);
            let token = time::timeout(Duration::from_secs(3), source.token())
                .await
                .unwrap()
                .unwrap();
            assert_eq!(token.access_token.expose_secret(), "continued");
        } else {
            assert!(request.contains("kt10000"));
            drop(socket);
        }
        assert_no_connection(listener);
    }
}

// 전송 종료나 발급 완료 뒤 수신 대기열에 남은 연결 확인
fn assert_no_connection(listener: TcpListener) {
    let socket = listener.into_std().unwrap();
    assert_eq!(socket.accept().unwrap_err().kind(), ErrorKind::WouldBlock);
}

#[tokio::test]
async fn order_timeout_is_terminal_and_unfinished_errors_retain_headers() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let http = HttpTransport::build(
        &base,
        fixed(),
        fast(),
        SystemClock,
        tls::client_config().unwrap(),
    )
    .unwrap();
    let client = Client::new(
        http,
        ClientOptions {
            writes: WritePolicy::ExplicitOptIn,
            ..Default::default()
        },
    )
    .unwrap();
    let request = order();
    for status in [0, 429, 503] {
        let result = stalled_response(&listener, client.kt10000(&request), "kt10000", status).await;
        if status == 0 {
            assert!(matches!(result, Err(ClientError::Transport)));
        } else {
            assert!(
                matches!(result,Err(ClientError::Http{status:actual,retry_after:Some(120)}) if actual==status)
            );
        }
    }
    assert_no_connection(listener);
}

#[tokio::test]
async fn stalled_issuance_defers_the_next_token_request() {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let clock = FakeClock::new();
    let http = HttpTransport::build(
        &base,
        automatic(),
        fast(),
        clock.clone(),
        tls::client_config().unwrap(),
    )
    .unwrap();
    let source = http.token_source().unwrap();
    assert!(
        stalled_response(&listener, source.token(), "au10001", 429)
            .await
            .is_err()
    );

    clock.advance(Duration::from_secs(119)).unwrap();
    tokio::select! {
        _ = listener.accept() => panic!("Retry-After 만료 전 추가 발급"),
        result = time::timeout(Duration::from_secs(5), source.token()) => assert!(result.unwrap().is_err()),
    }
    assert_no_connection(listener);
}

async fn stalled_response<T>(
    listener: &TcpListener,
    request: impl Future<Output = T>,
    api_id: &str,
    status: u16,
) -> T {
    let mut sending = pin!(request);
    let receive = async {
        let (mut socket, _) = listener.accept().await.unwrap();
        assert!(server::read_request(&mut socket).await.contains(api_id));
        if status != 0 {
            let partial = format!(
                "HTTP/1.1 {status} Slow\r\nRetry-After: 120\r\nContent-Length: 40\r\n\r\nx"
            );
            socket.write_all(partial.as_bytes()).await.unwrap();
        }
        socket
    };
    let _held = tokio::select! {
        result = time::timeout(Duration::from_secs(5), receive) => result.unwrap(),
        _ = &mut sending => panic!("{api_id} 응답 전 종료"),
    };

    // 요청을 받은 뒤 소켓을 열어 두고 실행할 작업이 없을 때만 가상 시각 진행
    time::pause();
    let start = time::Instant::now();
    let result = time::timeout(Duration::from_secs(31), sending)
        .await
        .unwrap();
    let elapsed = start.elapsed();
    time::resume();
    if status != 0 {
        assert!(
            (Duration::from_secs(5)..Duration::from_secs(6)).contains(&elapsed),
            "{api_id} {status} {elapsed:?}"
        );
    }
    result
}

#[tokio::test]
async fn both_clients_verify_tls_roots_and_server_name() {
    for (config, certificate, accepted) in [
        (tls::client_config().unwrap(), SERVER, false),
        (trusted(), OTHER_SERVER, false),
        (trusted(), SERVER, true),
    ] {
        for oauth in [false, true] {
            let listener = TcpListener::bind(("localhost", 0)).await.unwrap();
            let base = format!(
                "https://localhost:{}",
                listener.local_addr().unwrap().port()
            );
            let http = HttpTransport::build(
                &base,
                fixed(),
                HttpOptions {
                    max_read_retries: 0,
                    ..fast()
                },
                SystemClock,
                config.clone(),
            )
            .unwrap();
            let client = Client::new(http, ClientOptions::default()).unwrap();
            let request = async {
                if oauth {
                    client.token(&credentials()).await.map(drop)
                } else {
                    client.ka00001(&Ka00001Request {}).await.map(drop)
                }
            };
            let serve = async {
                let (socket, _) = listener.accept().await.unwrap();
                let result = tls_acceptor(certificate).accept(socket).await;
                assert_eq!(result.is_ok(), accepted);
                if let Ok(mut stream) = result {
                    let received = server::read_request(&mut stream).await;
                    assert_eq!(received.contains("au10001"), oauth);
                    let answer = if oauth { issued("synthetic") } else { ok() };
                    stream.write_all(answer.as_bytes()).await.unwrap();
                    stream.shutdown().await.unwrap();
                }
            };
            let (result, ()) = time::timeout(Duration::from_secs(10), async {
                tokio::join!(request, serve)
            })
            .await
            .unwrap();
            assert_eq!(result.is_ok(), accepted, "{result:?}");
        }
    }
    assert!(CryptoProvider::get_default().is_none());
}

#[tokio::test]
async fn failed_renewal_after_401_is_terminal() {
    let mut server = Server::start([
        issued("first"),
        reply(401, "", ""),
        reply(503, "", "private"),
    ])
    .await;
    let client = server.client(automatic());
    assert!(matches!(
        client.ka00001(&Ka00001Request {}).await,
        Err(ClientError::Protocol("token acquisition failed"))
    ));
    for id in ["au10001", "ka00001", "au10001"] {
        assert!(server.next().await.contains(id));
    }
    server.no_more();
}
