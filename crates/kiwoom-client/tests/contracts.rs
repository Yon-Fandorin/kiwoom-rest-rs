#![expect(
    clippy::expect_used,
    clippy::unwrap_used,
    reason = "테스트에서만 호출하는 보조 함수와 모의 전송"
)]

use std::{
    collections::{BTreeMap, VecDeque},
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use kiwoom_client::{
    ClientError, Secret,
    auth::{RevokeRequest, RevokeResponse, TokenRequest},
    domain::{
        accounts::{
            DomesticTransactionType, Kt00015Request, UsTransaction, UsTransactionType,
            Ust21100Request, Ust21100Response,
        },
        common::{BrokerDate, DomesticExchange, ProductType, SortOrder, YesNo},
    },
    rest::{Client, ClientOptions, HttpRequest, HttpResponse, Transport, WritePolicy},
};
use serde_json::{Value, json};

#[derive(Clone, Default)]
struct Mock {
    requests: Arc<Mutex<Vec<HttpRequest>>>,
    responses: Arc<Mutex<VecDeque<Result<HttpResponse, ClientError>>>>,
}

#[async_trait]
impl Transport for Mock {
    async fn execute(&self, r: HttpRequest) -> Result<HttpResponse, ClientError> {
        self.requests.lock().unwrap().push(r);
        self.responses
            .lock()
            .unwrap()
            .pop_front()
            .expect("unexpected request")
    }
}

fn response(
    status: u16,
    body: Value,
    headers: &[(&str, &str)],
) -> Result<HttpResponse, ClientError> {
    Ok(HttpResponse {
        status,
        headers: headers
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
        body,
    })
}

fn setup(
    responses: Vec<Result<HttpResponse, ClientError>>,
    max_pages: usize,
) -> (Mock, Client<Mock>) {
    let mock = Mock::default();
    mock.responses.lock().unwrap().extend(responses);
    let options = ClientOptions {
        max_pages,
        ..ClientOptions::default()
    };
    let client = Client::new(mock.clone(), options).unwrap();
    (mock, client)
}

fn request() -> Ust21100Request {
    Ust21100Request {
        strt_dt: BrokerDate::new("20250101").unwrap(),
        end_dt: BrokerDate::new("20251231").unwrap(),
        tp: UsTransactionType::All,
        stex_tp: None,
        stk_cd: None,
        krw_repl_skip_yn: YesNo::No,
    }
}

fn token() -> Secret {
    Secret::new("offline-fixture-token".into())
}

// 빈 OAuth 입력은 전송 전에 거부해 요청 기록을 남기지 않음
#[tokio::test]
async fn empty_oauth_values_are_rejected_before_transport() {
    let (mock, client) = setup(vec![], 2);
    for (field, request) in [
        ("appkey", TokenRequest::new(Secret::new("".into()), token())),
        (
            "secretkey",
            TokenRequest::new(token(), Secret::new(" ".into())),
        ),
    ] {
        assert!(
            matches!(
                client.token(&request).await,
                Err(ClientError::InvalidRequest(_))
            ),
            "{field}"
        );
    }
    let request = RevokeRequest::new(token(), token(), Secret::new("".into()));
    assert!(matches!(
        client.revoke(&request).await,
        Err(ClientError::InvalidRequest(_))
    ));
    assert!(mock.requests.lock().unwrap().is_empty());
}

// 다음 페이지 커서를 그대로 전송
// 응답의 원본 필드 보존
#[tokio::test]
async fn pagination_sends_exact_cursor_and_preserves_original_fields() {
    let (mock, client) = setup(
        vec![
            response(
                200,
                json!({
                    "return_code": 0,
                    "future_field": {"page": 1},
                    "result_list": [{
                        "deal_no": "000000001",
                        "exct_amt": "+000001.20",
                        "future_field": {"x": 1}
                    }]
                }),
                &[("cont-yn", "Y"), ("next-key", "cursor-1")],
            ),
            response(
                200,
                json!({"return_code":0,"result_list":[{"deal_no":"000000002","crnc_code":"USD"}]}),
                &[("cont-yn", "N")],
            ),
        ],
        10,
    );
    let pages = client.ust21100(&request()).await.unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].response_headers["next-key"], "cursor-1");
    assert_eq!(pages[0].typed.extra["future_field"], json!({"page": 1}));
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), pages[0].raw);
    assert_eq!(
        pages[0].typed.result_list.as_ref().unwrap()[0]
            .exct_amt
            .as_deref(),
        Some("+000001.20")
    );
    assert_eq!(
        pages[0].typed.result_list.as_ref().unwrap()[0].extra["future_field"],
        json!({"x":1})
    );
    assert_eq!(pages[0].raw["result_list"][0]["future_field"]["x"], 1);
    let requests = mock.requests.lock().unwrap();
    assert_eq!(requests[0].path, "/api/us/acnt");
    assert_eq!(requests[0].api_id, "ust21100");
    assert!(requests[0].continuation.is_none());
    assert_eq!(requests[1].continuation.as_deref(), Some("cursor-1"));
    assert_eq!(requests[0].body["tp"], "0");
    assert!(requests[0].body.get("stk_cd").is_none());
    assert!(requests[0].body.get("stex_tp").is_none());
}

// 커서가 반복되면 부분 성공을 반환하지 않고 오류로 처리
#[tokio::test]
async fn repeated_cursor_is_rejected_without_returning_partial_success() {
    let page = || {
        response(
            200,
            json!({"return_code":0}),
            &[("cont-yn", "Y"), ("next-key", "same")],
        )
    };
    let (mock, client) = setup(vec![page(), page()], 10);
    assert!(matches!(
        client.ust21100(&request()).await,
        Err(ClientError::Protocol("repeated pagination cursor"))
    ));
    assert_eq!(mock.requests.lock().unwrap().len(), 2);
}

// 페이지 한도 초과와 커서 누락은 성공으로 처리하지 않음
#[tokio::test]
async fn bounded_pages_and_missing_cursor_fail_closed() {
    let (_, client) = setup(
        vec![response(
            200,
            json!({"return_code":0}),
            &[("cont-yn", "Y"), ("next-key", "next")],
        )],
        1,
    );
    assert!(matches!(
        client.ust21100(&request()).await,
        Err(ClientError::PageLimit)
    ));
    let (_, client) = setup(
        vec![response(200, json!({"return_code":0}), &[("cont-yn", "Y")])],
        2,
    );
    assert!(matches!(
        client.ust21100(&request()).await,
        Err(ClientError::Protocol(_))
    ));
}

#[test]
fn first_four_digit_detail_code_respects_message_boundaries() {
    for (message, expected) in [
        ("[09:30] 오류 [8005:거절", Some(8005)),
        ("CODE=1701 [8005:거절]", Some(1701)),
        ("[8005:거절] CODE=1701", Some(8005)),
        ("CODE=1700.5", None),
        ("한CODE=8005", None),
        ("CODE=8005한", None),
        ("_CODE=8005 CODE=8005_ ３CODE=8005 CODE=8005３", None),
        ("CODE=123 [12345:오류] CODE=+123", None),
        ("CODE=8005", Some(8005)),
    ] {
        assert!(
            matches!(ClientError::api(-1, Some(message)), ClientError::Api { detail_code, .. } if detail_code == expected),
            "상세 코드 판정 {message}"
        );
    }
}

// 업무 오류와 정수 결과 코드가 없는 응답의 구분
#[tokio::test]
async fn business_error_and_malformed_success_have_distinct_errors() {
    let (mock, client) = setup(
        vec![response(
            200,
            json!({"return_code":123,"return_msg":"broker detail"}),
            &[],
        )],
        2,
    );
    assert!(matches!(
        client.ust21100(&request()).await,
        Err(ClientError::Api {
            return_code: 123,
            detail_code: None
        })
    ));
    assert_eq!(mock.requests.lock().unwrap().len(), 1);
    let (_, client) = setup(vec![response(200, json!({}), &[])], 2);
    assert!(matches!(
        client.ust21100(&request()).await,
        Err(ClientError::Protocol("missing integer return_code"))
    ));
}

// 토큰 발급·폐기 요청 경로와 응답 타입 확인
#[tokio::test]
async fn oauth_token_and_revoke_are_typed() {
    let (mock, client) = setup(
        vec![
            response(
                200,
                json!({"return_code":0,"expires_dt":"20261013000000","token_type":"Bearer","token":"offline-response-token"}),
                &[],
            ),
            response(200, json!({"return_code":0}), &[]),
        ],
        2,
    );
    let req = TokenRequest::new(
        Secret::new("offline-key".into()),
        Secret::new("offline-secret".into()),
    );
    let result = client.token(&req).await.unwrap();
    assert_eq!(result.token.expose(), "offline-response-token");
    assert!(!format!("{result:?}").contains("offline-response-token"));
    let revoke = RevokeRequest::new(
        Secret::new("offline-key".into()),
        Secret::new("offline-secret".into()),
        result.token,
    );
    let revoked: RevokeResponse = client.revoke(&revoke).await.unwrap();
    assert_eq!(revoked.return_code, 0);
    let requests = mock.requests.lock().unwrap();
    assert_eq!(requests[0].path, "/oauth2/token");
    assert_eq!(requests[0].body["grant_type"], "client_credentials");
    assert_eq!(requests[1].path, "/oauth2/revoke");
    assert_eq!(requests[1].api_id, "au10002");
}

// 금융 변경의 기본 차단과 명시적 허용, 디버그 출력의 비밀값 가림
#[test]
fn write_opt_in_and_debug_redaction() {
    let (_, client) = setup(vec![], 2);
    assert!(matches!(
        client.require_write_opt_in(),
        Err(ClientError::WritesDisabled)
    ));
    assert!(WritePolicy::ExplicitOptIn.require().is_ok());
    let secret = Secret::new("fixture-secret".into());
    assert_eq!(format!("{secret:?}"), "[REDACTED]");
    let mut req = HttpRequest::read_only(
        "/oauth2/token",
        "au10001",
        json!({"secretkey":"fixture-secret"}),
    );
    req.continuation = Some("fixture-cursor".into());
    let debug = format!("{req:?}");
    assert!(debug.contains("au10001"));
    assert!(!debug.contains("fixture-"));
}

// 문서에 없는 날짜와 열거 값을 추정해 허용하지 않음
#[test]
fn documented_dates_and_enum_values_reject_guesses() {
    assert!(BrokerDate::new("20250229").is_err());
    assert!(BrokerDate::new("2025-01-01").is_err());
    assert!(serde_json::from_value::<UsTransactionType>(json!("8")).is_err());
    assert_eq!(serde_json::to_value(UsTransactionType::Buys).unwrap(), "4");
    let row: UsTransaction =
        serde_json::from_value(json!({"exct_amt":"10.00","tax_tot_amt":"2.00","uv_exrt":"100.00"}))
            .unwrap();
    // exct_amt의 소수점 이하 두 자리 보존, 생략된 crnc_code는 None
    assert_eq!(row.exct_amt.as_deref(), Some("10.00"));
    assert!(row.crnc_code.is_none());
}

// 국내 조회에 문서의 배열 필드와 요청 경로 사용
#[tokio::test]
async fn domestic_contract_uses_documented_array_and_path() {
    let (mock, client) = setup(
        vec![response(
            200,
            json!({
                "return_code": 0,
                "future_field": ["+0001", ""],
                "trst_ovrl_trde_prps_array": [{
                    "trde_no": "000000001",
                    "trde_qty_jwa_cnt": "0000010",
                    "orig_deal_no": "000000000"
                }]
            }),
            &[],
        )],
        2,
    );
    let r = Kt00015Request {
        strt_dt: BrokerDate::new("20250101").unwrap(),
        end_dt: BrokerDate::new("20250131").unwrap(),
        tp: DomesticTransactionType::Buys,
        stk_cd: None,
        crnc_cd: None,
        gds_tp: ProductType::DomesticStock,
        frgn_stex_code: None,
        dmst_stex_tp: DomesticExchange::All,
        qry_sort_tp: Some(SortOrder::Oldest),
    };
    let pages = client.kt00015(&r).await.unwrap();
    assert_eq!(pages[0].typed.extra["future_field"], json!(["+0001", ""]));
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), pages[0].raw);
    assert_eq!(
        pages[0].typed.trst_ovrl_trde_prps_array.as_ref().unwrap()[0]
            .trde_qty_jwa_cnt
            .as_deref(),
        Some("0000010")
    );
    let requests = mock.requests.lock().unwrap();
    assert_eq!(requests[0].path, "/api/dostk/acnt");
    assert_eq!(requests[0].api_id, "kt00015");
    assert_eq!(requests[0].body["dmst_stex_tp"], "%");
    assert!(requests[0].body.get("stk_cd").is_none());
}

// 누락된 목록과 명시적으로 비어 있는 목록을 구분
#[test]
fn omitted_collection_is_distinct_from_confirmed_empty() {
    let omitted: Ust21100Response = serde_json::from_value(json!({})).unwrap();
    let empty: Ust21100Response = serde_json::from_value(json!({"result_list":[]})).unwrap();
    assert!(omitted.result_list.is_none());
    assert!(empty.result_list.unwrap().is_empty());
}

// 응답 API 불일치와 잘못된 날짜는 성공으로 처리하지 않음
#[tokio::test]
async fn response_api_mismatch_and_invalid_dates_fail_closed() {
    let (_, client) = setup(
        vec![response(
            200,
            json!({"return_code":0}),
            &[("api-id", "kt00015")],
        )],
        2,
    );
    assert!(matches!(
        client.ust21100(&request()).await,
        Err(ClientError::Protocol("response API identifier mismatch"))
    ));
    let (mock, client) = setup(vec![], 2);
    let mut r = request();
    r.strt_dt = BrokerDate::new("20260101").unwrap();
    assert!(matches!(
        client.ust21100(&r).await,
        Err(ClientError::InvalidRequest(_))
    ));
    assert!(mock.requests.lock().unwrap().is_empty());
}

// 헤더 이름의 대소문자와 무관하게 연속 조회와 응답 식별자의 의미 유지
#[tokio::test]
async fn mixed_case_headers_are_checked_and_pagination_is_not_truncated() {
    let (mock, client) = setup(
        vec![
            response(
                200,
                json!({"return_code":0}),
                &[
                    ("Cont-Yn", "Y"),
                    ("Next-Key", "cursor"),
                    ("Api-Id", "ust21100"),
                ],
            ),
            response(
                200,
                json!({"return_code":0}),
                &[("CONT-YN", "N"), ("API-ID", "ust21100")],
            ),
        ],
        3,
    );
    let pages = client.ust21100(&request()).await.unwrap();
    assert_eq!(pages.len(), 2);
    assert_eq!(pages[0].response_headers["next-key"], "cursor");
    assert_eq!(
        mock.requests.lock().unwrap()[1].continuation.as_deref(),
        Some("cursor")
    );
    for headers in [
        vec![("Api-Id", "wrong")],
        vec![("cont-yn", "N"), ("Cont-Yn", "N")],
        vec![("Cont-Yn", "é")],
    ] {
        let (mock, client) = setup(vec![response(200, json!({"return_code":0}), &headers)], 3);
        assert!(
            matches!(
                client.ust21100(&request()).await,
                Err(ClientError::Protocol(_))
            ),
            "{headers:?}"
        );
        assert_eq!(mock.requests.lock().unwrap().len(), 1, "{headers:?}");
    }
    let (mock, client) = setup(
        vec![response(429, Value::Null, &[("Retry-After", "120")])],
        3,
    );
    assert!(matches!(
        client.ust21100(&request()).await,
        Err(ClientError::Http {
            retry_after: Some(120),
            ..
        })
    ));
    assert_eq!(mock.requests.lock().unwrap().len(), 1);
}

#[tokio::test]
async fn single_page_preserves_invalid_continuation_evidence_and_validates_cursor_before_io() {
    let (mock, client) = setup(
        vec![
            response(200, json!({"return_code":0}), &[("cont-yn", "Y")]),
            response(200, json!({"return_code":0}), &[]),
        ],
        2,
    );
    for invalid in [" ", &"x".repeat(51), "a\nb", "a\tb", "a\x7fb", "한글"] {
        assert!(
            matches!(
                client.ust21100_page(&request(), Some(invalid)).await,
                Err(ClientError::InvalidRequest(_))
            ),
            "커서 {invalid:?}"
        );
        assert!(mock.requests.lock().unwrap().is_empty(), "커서 {invalid:?}");
    }

    let page = client.ust21100_page(&request(), None).await.unwrap();
    assert_eq!(page.response_headers["cont-yn"], "Y");
    assert_eq!(mock.requests.lock().unwrap().len(), 1);

    let cursor = "x".repeat(50);
    client
        .ust21100_page(&request(), Some(&cursor))
        .await
        .unwrap();
    assert_eq!(
        mock.requests.lock().unwrap()[1].continuation.as_ref(),
        Some(&cursor)
    );
}
