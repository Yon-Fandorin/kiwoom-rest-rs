#![expect(
    clippy::unwrap_used,
    reason = "테스트에서만 호출하는 보조 함수와 모의 전송"
)]

use std::{
    any::type_name,
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use kiwoom_client::{
    ClientError,
    domain::orders::*,
    rest::{Client, ClientOptions, HttpRequest, HttpResponse, Transport, WritePolicy},
};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::{Value, json};

#[derive(Clone, Default)]
struct Mock {
    requests: Arc<Mutex<Vec<HttpRequest>>>,
    responses: Arc<Mutex<Vec<HttpResponse>>>,
}

#[async_trait]
impl Transport for Mock {
    async fn execute(&self, r: HttpRequest) -> Result<HttpResponse, ClientError> {
        self.requests.lock().unwrap().push(r);
        if self.responses.lock().unwrap().is_empty() {
            return Err(ClientError::Transport);
        }
        Ok(self.responses.lock().unwrap().remove(0))
    }
}

fn client(mock: Mock, writes: WritePolicy) -> Client<Mock> {
    Client::new(
        mock,
        ClientOptions {
            writes,
            ..Default::default()
        },
    )
    .unwrap()
}

fn fixture(mock: &Mock, body: Value, status: u16) {
    mock.responses.lock().unwrap().push(HttpResponse {
        status,
        headers: BTreeMap::new(),
        body,
    });
}

// 예약 주문 응답과 각 행을 다시 직렬화할 때 원래 필드명과 미지의 필드를 보존하고 생략된 필드는 제외
#[test]
fn reservation_response_preserves_wire_keys_and_extra_fields() {
    let raw = json!({
        "result_list": [{"ord_no": "0002468", "ord_qty": "0003", "new_field": [1, 2]}],
        "return_code": 0,
        "new_flag": true
    });
    let response: Kt03317Response = serde_json::from_value(raw.clone()).unwrap();

    assert_eq!(serde_json::to_value(response).unwrap(), raw);
}

trait WriteFixture {
    fn body() -> Value;
}

// 금융 변경 요청의 정상 본문은 그대로 직렬화하고 오타 필드를 추가하면 역직렬화 거부
#[test]
fn financial_requests_reject_unknown_fields() {
    fn check<Q: WriteFixture + Serialize + DeserializeOwned>() {
        let mut body = Q::body();
        let request: Q = serde_json::from_value(body.clone()).unwrap();
        assert_eq!(
            serde_json::to_value(request).unwrap(),
            body,
            "{}",
            type_name::<Q>()
        );
        body["ord_qyt"] = json!("1");
        assert!(
            serde_json::from_value::<Q>(body).is_err(),
            "{}",
            type_name::<Q>()
        );
    }

    let cases: [fn(); 30] = [
        check::<Kt10000Request>,
        check::<Kt10001Request>,
        check::<Kt10002Request>,
        check::<Kt10003Request>,
        check::<Kt10006Request>,
        check::<Kt10007Request>,
        check::<Kt10008Request>,
        check::<Kt10009Request>,
        check::<Kt03311Request>,
        check::<Kt03312Request>,
        check::<Kt03313Request>,
        check::<Kt03315Request>,
        check::<Kt03316Request>,
        check::<Kt03320Request>,
        check::<Kt03321Request>,
        check::<Kt14401Request>,
        check::<Kt14402Request>,
        check::<Kt14403Request>,
        check::<Kt50000Request>,
        check::<Kt50001Request>,
        check::<Kt50002Request>,
        check::<Kt50003Request>,
        check::<Ust20000Request>,
        check::<Ust20001Request>,
        check::<Ust20002Request>,
        check::<Ust20003Request>,
        check::<Ust21200Request>,
        check::<Ust21201Request>,
        check::<Ust21203Request>,
        check::<Ust31302Request>,
    ];
    for case in cases {
        case();
    }
}

macro_rules! write_case {
    ($id:ident, $request:ident, $body:expr, $path:literal, { $($field:ident: $value:literal),+ }) => {
        impl WriteFixture for $request {
            fn body() -> Value {
                $body
            }
        }

        // 금융 요청은 기본 정책에서 전송 전에 거부
        // 명시적으로 허용한 경우에만 한 번 전송하고 요청과 응답 확인
        #[tokio::test]
        async fn $id() {
            let body = $request::body();
            let request: $request = serde_json::from_value(body.clone()).unwrap();
            let mock = Mock::default();

            let denied = Client::new(mock.clone(), ClientOptions::default()).unwrap();
            assert!(matches!(
                denied.$id(&request).await,
                Err(ClientError::WritesDisabled)
            ));
            assert!(mock.requests.lock().unwrap().is_empty());

            let mut response = json!({"return_code":0,"future":"kept"});
            $(response[stringify!($field)] = json!($value);)+
            fixture(&mock, response, 200);
            let enabled = client(mock.clone(), WritePolicy::ExplicitOptIn);
            let page = enabled.$id(&request).await.unwrap();
            assert_eq!(page.raw["future"], "kept");
            $(assert_eq!(page.typed.$field.as_deref(), Some($value));)+
            assert_eq!(page.typed.extra["future"], "kept");

            let requests = mock.requests.lock().unwrap();
            assert_eq!(requests.len(), 1);
            assert_eq!(requests[0].body, body);
            assert_eq!(requests[0].api_id, stringify!($id));
            assert_eq!(requests[0].path, $path);
        }
    };
}

write_case!(
    kt10000,
    Kt10000Request,
    json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","ord_uv":"100","cond_uv":"50"}),
    "/api/dostk/ordr",
    { ord_no: "0002468", dmst_stex_tp: "KRX" }
);

write_case!(
    kt10001,
    Kt10001Request,
    json!({"dmst_stex_tp":"NXT","stk_cd":"005930","ord_qty":"1","trde_tp":"3"}),
    "/api/dostk/ordr",
    { ord_no: "0002468", dmst_stex_tp: "NXT" }
);

write_case!(
    kt10002,
    Kt10002Request,
    json!({"dmst_stex_tp":"SOR","orig_ord_no":"0000001","stk_cd":"005930","mdfy_qty":"0","mdfy_uv":"100","mdfy_cond_uv":"50"}),
    "/api/dostk/ordr",
    { ord_no: "0002469", base_orig_ord_no: "0002468", mdfy_qty: "+00000000003", dmst_stex_tp: "SOR" }
);

write_case!(
    kt10003,
    Kt10003Request,
    json!({"dmst_stex_tp":"KRX","orig_ord_no":"0000001","stk_cd":"005930","cncl_qty":"0"}),
    "/api/dostk/ordr",
    { ord_no: "0002470", base_orig_ord_no: "0002468", cncl_qty: "+00000000002" }
);

write_case!(
    kt50000,
    Kt50000Request,
    json!({"stk_cd":"M04020000","ord_qty":"1","ord_uv":"100","trde_tp":"00"}),
    "/api/dostk/ordr",
    { ord_no: "0003571" }
);

write_case!(
    kt50001,
    Kt50001Request,
    json!({"stk_cd":"M04020100","ord_qty":"1","ord_uv":"100","trde_tp":"20"}),
    "/api/dostk/ordr",
    { ord_no: "0003572" }
);

write_case!(
    kt50002,
    Kt50002Request,
    json!({"stk_cd":"M04020000","orig_ord_no":"0000001","mdfy_qty":"0","mdfy_uv":"100"}),
    "/api/dostk/ordr",
    { ord_no: "0002469", base_orig_ord_no: "0002468", mdfy_qty: "+00000000003" }
);

write_case!(
    kt50003,
    Kt50003Request,
    json!({"stk_cd":"M04020100","orig_ord_no":"0000001","cncl_qty":"0"}),
    "/api/dostk/ordr",
    { ord_no: "0002470", base_orig_ord_no: "0002468", cncl_qty: "+00000000002" }
);

write_case!(
    kt10006,
    Kt10006Request,
    json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","ord_uv":"100"}),
    "/api/dostk/crdordr",
    { ord_no: "0002468", dmst_stex_tp: "KRX" }
);

write_case!(
    kt10007,
    Kt10007Request,
    json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","ord_uv":"100","crd_deal_tp":"33","crd_loan_dt":"20261001"}),
    "/api/dostk/crdordr",
    { ord_no: "0002468", dmst_stex_tp: "KRX" }
);

write_case!(
    kt10008,
    Kt10008Request,
    json!({"dmst_stex_tp":"KRX","orig_ord_no":"0000001","stk_cd":"005930","mdfy_qty":"0","mdfy_uv":"100"}),
    "/api/dostk/crdordr",
    { ord_no: "0002469", base_orig_ord_no: "0002468", mdfy_qty: "+00000000003", dmst_stex_tp: "SOR" }
);

write_case!(
    kt10009,
    Kt10009Request,
    json!({"dmst_stex_tp":"KRX","orig_ord_no":"0000001","stk_cd":"005930","cncl_qty":"0"}),
    "/api/dostk/crdordr",
    { ord_no: "0002470", base_orig_ord_no: "0002468", cncl_qty: "+00000000002" }
);

write_case!(
    ust20000,
    Ust20000Request,
    json!({"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"00","ord_uv":"1.25"}),
    "/api/us/ordr",
    { stk_nm: "합성 주식", ord_no: "000024681", fc_entra: "00001234.50", tdy_rebuy_useda: "00000012.50", pred_rebuy_useda: "00000006.25", trst_prof_ch: "00000003.75" }
);

write_case!(
    ust20001,
    Ust20001Request,
    json!({"stex_tp":"NY","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"34","ord_uv":"1.25","stop_pric":"1.20"}),
    "/api/us/ordr",
    { stk_nm: "합성 주식", ord_no: "000024682", poss_qty: "000000000005", tdy_resel_usedq: "000000000002", pred_resel_usedq: "000000000001" }
);

write_case!(
    ust20002,
    Ust20002Request,
    json!({"orig_ord_no":"000000001","stex_tp":"NA","stk_cd":"SYNTH","mdfy_uv":"1.25","stop_pric":"1.2"}),
    "/api/us/ordr",
    { stk_nm: "합성 주식", ord_no: "000024683", fc_entra: "00001234.50", tdy_rebuy_useda: "00000012.50", pred_rebuy_useda: "00000006.25", trst_prof_ch: "00000003.75", mdfy_ord_qty: "000000000003" }
);

write_case!(
    ust20003,
    Ust20003Request,
    json!({"orig_ord_no":"000000001","stex_tp":"ND","stk_cd":"SYNTH"}),
    "/api/us/ordr",
    { stk_nm: "합성 주식", ord_no: "000024684", cncl_ord_qty: "000000000002" }
);

write_case!(
    ust21200,
    Ust21200Request,
    json!({"rsrv_ord_tp":"2","rsrv_strt_dt":"20261020","rsrv_end_dt":"20261021","stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"00","ord_uv":"1.25"}),
    "/api/us/ordr",
    { rsrv_ord_no: "000000024681", frcs_dt: "20261020" }
);

write_case!(
    ust21201,
    Ust21201Request,
    json!({"rsrv_ord_tp":"1","stex_tp":"NY","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"35","stop_pric":"1.20"}),
    "/api/us/ordr",
    { rsrv_ord_no: "000000024682", frcs_dt: "20261021" }
);

write_case!(
    ust31302,
    Ust31302Request,
    json!({"exch_tp":"1","fc_exmn_amt":"100"}),
    "/api/us/exchange",
    { sell_aplc_exrt: "001350.25", buy_aplc_exrt: "001350.75", aplc_exrt: "001350.50", entra_prerm: "000000000200000", entra_nowrm: "000000000199900", fc_entra_prerm: "000000010.00", fc_entra_nowrm: "000000010.07", krw_exmn_amt: "000000000000100", sell_fc_amt: "00000000000100.00", buy_fc_amt: "00000000000000.07" }
);

impl WriteFixture for Ust21203Request {
    fn body() -> Value {
        json!({"rsrv_dt":"20261020","rsrv_ord_no":"000000000001","stex_tp":"ND","stk_cd":"SYNTH"})
    }
}

// 명시적으로 쓰기를 허용한 예약주문 취소의 미지 응답 필드와 전송 본문 검증
#[tokio::test]
async fn ust21203() {
    let body = Ust21203Request::body();
    let r: Ust21203Request = serde_json::from_value(body.clone()).unwrap();
    let m = Mock::default();
    assert!(matches!(
        client(m.clone(), WritePolicy::Deny).ust21203(&r).await,
        Err(ClientError::WritesDisabled)
    ));
    assert!(m.requests.lock().unwrap().is_empty());
    fixture(
        &m,
        json!({"return_code":0,"filler":" ","future":"retained"}),
        200,
    );
    let p = client(m.clone(), WritePolicy::ExplicitOptIn)
        .ust21203(&r)
        .await
        .unwrap();
    assert_eq!(p.typed.filler.as_deref(), Some(" "));
    assert_eq!(p.raw["future"], "retained");
    assert_eq!(p.typed.extra["future"], "retained");
    let sent = m.requests.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].body, body);
    assert_eq!(sent[0].path, "/api/us/ordr");
    assert_eq!(sent[0].api_id, "ust21203");
}

// 읽기 정책에서 주문 조회에 문서의 요청·응답 필드 사용
#[tokio::test]
async fn read_only_order_queries() {
    let mock = Mock::default();
    let reader = client(mock.clone(), WritePolicy::Deny);

    let day_body = json!({"rsrv_ord_tp":"0","ord_send_dt":"20261020"});
    let day: Ust21204Request = serde_json::from_value(day_body.clone()).unwrap();
    fixture(
        &mock,
        json!({"return_code":0, "result_list":[{
            "rsrv_dt":"20261019", "rsrv_ord_no":"000000024681",
            "ord_qty":"000000000003", "ord_uv":"+001.25",
            "rsrv_strt_dt":"20261020", "rsrv_end_dt":"20261021", "future":"kept"
        }]}),
        200,
    );
    let day_pages = reader.ust21204(&day).await.unwrap();
    let day_row = &day_pages[0].typed.result_list.as_ref().unwrap()[0];
    assert_eq!(day_row.rsrv_dt.as_deref(), Some("20261019"));
    assert_eq!(day_row.rsrv_ord_no.as_deref(), Some("000000024681"));
    assert_eq!(day_row.ord_qty.as_deref(), Some("000000000003"));
    assert_eq!(day_row.ord_uv.as_deref(), Some("+001.25"));
    assert_eq!(day_row.rsrv_strt_dt.as_deref(), Some("20261020"));
    assert_eq!(day_row.rsrv_end_dt.as_deref(), Some("20261021"));
    assert_eq!(day_row.extra["future"], "kept");
    assert_eq!(day_pages[0].raw["result_list"][0]["future"], "kept");
    {
        let sent = mock.requests.lock().unwrap();
        assert_eq!(sent.len(), 1);
        assert_eq!(sent[0].body, day_body);
        assert_eq!(sent[0].path, "/api/us/ordr");
        assert_eq!(sent[0].api_id, "ust21204");
    }

    let history_body = json!({
        "fr_rsrv_dt":"20261001", "to_rsrv_dt":"20261020", "rsrv_ord_tp":"4",
        "rsrv_cncl_yn":"N", "rsrv_proc_tp":"%", "slby_tp":"0",
        "stex_tp":"ND", "stk_cd":"SYNTH", "base_dt_tp":"1"
    });
    let history: Ust21205Request = serde_json::from_value(history_body.clone()).unwrap();
    fixture(
        &mock,
        json!({"return_code":0, "result_list":[{
            "rsrv_ord_no":"000000024682", "ord_qty":"000000000002",
            "ord_uv":"001.25", "stop_pric":"001.20", "rsrv_cncl_yn":"N",
            "proc_tp":"0", "future":"kept"
        }]}),
        200,
    );
    let history_pages = reader.ust21205(&history).await.unwrap();
    let history_row = &history_pages[0].typed.result_list.as_ref().unwrap()[0];
    assert_eq!(history_row.rsrv_ord_no.as_deref(), Some("000000024682"));
    assert_eq!(history_row.ord_qty.as_deref(), Some("000000000002"));
    assert_eq!(history_row.ord_uv.as_deref(), Some("001.25"));
    assert_eq!(history_row.stop_pric.as_deref(), Some("001.20"));
    assert_eq!(history_row.rsrv_cncl_yn.as_deref(), Some("N"));
    assert_eq!(history_row.proc_tp.as_deref(), Some("0"));
    assert_eq!(history_row.extra["future"], "kept");
    {
        let sent = mock.requests.lock().unwrap();
        assert_eq!(sent.len(), 2);
        assert_eq!(sent[1].body, history_body);
        assert_eq!(sent[1].path, "/api/us/ordr");
        assert_eq!(sent[1].api_id, "ust21205");
    }

    let capacity_body = json!({"stk_cd":"SYNTH","uv":"1.25","stex_tp":"ND"});
    let capacity: Ust31490Request = serde_json::from_value(capacity_body.clone()).unwrap();
    fixture(
        &mock,
        json!({
            "return_code":0, "stk_profa_rt":"50%", "ord_alowq_50":"000000000001",
            "ord_alowa_50":"001234.50", "fc_entra":"000100.25", "krw_ord_rqst_yn":"N",
            "crnc_code":"USD", "future":"kept"
        }),
        200,
    );
    let capacity_pages = reader.ust31490(&capacity).await.unwrap();
    let amounts = &capacity_pages[0].typed;
    assert_eq!(amounts.stk_profa_rt.as_deref(), Some("50%"));
    assert_eq!(amounts.krw_ord_rqst_yn.as_deref(), Some("N"));
    assert_eq!(amounts.ord_alowa_50.as_deref(), Some("001234.50"));
    assert_eq!(amounts.ord_alowq_50.as_deref(), Some("000000000001"));
    assert_eq!(amounts.fc_entra.as_deref(), Some("000100.25"));
    assert_eq!(amounts.crnc_code.as_deref(), Some("USD"));
    assert_eq!(amounts.extra["future"], "kept");
    let sent = mock.requests.lock().unwrap();
    assert_eq!(sent.len(), 3);
    assert_eq!(sent[2].body, capacity_body);
    assert_eq!(sent[2].api_id, "ust31490");
    assert_eq!(sent[2].path, "/api/us/ordr");
}

// 허용한 환전 호출에서 HTTP 오류와 전송 실패 구분
#[tokio::test]
async fn exchange_preserves_http_and_transport_errors() {
    let request: Ust31302Request =
        serde_json::from_value(json!({"exch_tp":"1","fc_exmn_amt":"100"})).unwrap();
    let mock = Mock::default();
    fixture(&mock, Value::Null, 503);
    let client = client(mock.clone(), WritePolicy::ExplicitOptIn);
    assert!(matches!(
        client.ust31302(&request).await,
        Err(ClientError::Http { status: 503, .. })
    ));
    assert!(matches!(
        client.ust31302(&request).await,
        Err(ClientError::Transport)
    ));
    assert_eq!(mock.requests.lock().unwrap().len(), 2);
}

macro_rules! rejects_before_io {
    ($name:ident, $method:ident, $request:ident, $bodies:expr) => {
        // 정상 경로에서 입력 하나만 잘못되어도 클라이언트가 전송 전에 거부
        #[tokio::test]
        async fn $name() {
            let mock = Mock::default();
            let enabled = client(mock.clone(), WritePolicy::ExplicitOptIn);
            for body in $bodies {
                let request: $request = serde_json::from_value(body.clone()).unwrap();
                assert!(
                    matches!(
                        enabled.$method(&request).await,
                        Err(ClientError::InvalidRequest(_))
                    ),
                    "거부되지 않은 입력: {body}"
                );
                assert!(mock.requests.lock().unwrap().is_empty(), "{body}");
            }
        }
    };
}

rejects_before_io!(
    cash_modify_requires_seven_digit_order_number,
    kt10002,
    Kt10002Request,
    ["000001", "00000001", "00000A1"].map(|number| json!({
        "dmst_stex_tp":"KRX", "orig_ord_no":number, "stk_cd":"005930", "mdfy_qty":"0", "mdfy_uv":"100"
    }))
);

rejects_before_io!(
    cash_cancel_requires_seven_digit_order_number,
    kt10003,
    Kt10003Request,
    ["000001", "00000001", "00000A1"].map(|number| json!({
        "dmst_stex_tp":"KRX", "orig_ord_no":number, "stk_cd":"005930", "cncl_qty":"0"
    }))
);

rejects_before_io!(
    credit_modify_requires_seven_digit_order_number,
    kt10008,
    Kt10008Request,
    ["000001", "00000001", "00000A1"].map(|number| json!({
        "dmst_stex_tp":"KRX", "orig_ord_no":number, "stk_cd":"005930", "mdfy_qty":"0", "mdfy_uv":"100"
    }))
);

rejects_before_io!(
    credit_cancel_requires_seven_digit_order_number,
    kt10009,
    Kt10009Request,
    ["000001", "00000001", "00000A1"].map(|number| json!({
        "dmst_stex_tp":"KRX", "orig_ord_no":number, "stk_cd":"005930", "cncl_qty":"0"
    }))
);

rejects_before_io!(
    gold_modify_requires_seven_digit_order_number,
    kt50002,
    Kt50002Request,
    ["000001", "00000001", "00000A1"].map(|number| json!({
        "orig_ord_no":number, "stk_cd":"M04020000", "mdfy_qty":"0", "mdfy_uv":"100"
    }))
);

rejects_before_io!(
    gold_cancel_requires_seven_digit_order_number,
    kt50003,
    Kt50003Request,
    ["000001", "00000001", "00000A1"].map(|number| json!({
        "orig_ord_no":number, "stk_cd":"M04020100", "cncl_qty":"0"
    }))
);

rejects_before_io!(
    reservation_cancel_requires_twelve_digit_number,
    ust21203,
    Ust21203Request,
    ["00000000001", "0000000000001", "00000000000A"].map(|number| json!({
        "rsrv_dt":"20261020", "rsrv_ord_no":number, "stex_tp":"ND", "stk_cd":"SYNTH"
    }))
);

rejects_before_io!(
    supplied_history_number_requires_twelve_digits,
    ust21205,
    Ust21205Request,
    ["", "00000000001", "0000000000001", "00000000000A"]
        .map(|number| json!({"fr_rsrv_ord_no":number}))
);

#[tokio::test]
async fn reservation_history_preserves_leading_zeros_in_start_number() {
    let mock = Mock::default();
    let body = json!({"fr_rsrv_ord_no":"000000012345"});
    let request: Ust21205Request = serde_json::from_value(body.clone()).unwrap();
    fixture(&mock, json!({"return_code":0}), 200);

    client(mock.clone(), WritePolicy::Deny)
        .ust21205(&request)
        .await
        .unwrap();

    let sent = mock.requests.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].body, body);
}

rejects_before_io!(
    domestic_quantity_is_rejected_independently_of_exchange,
    kt10000,
    Kt10000Request,
    ["-1", "1.5", "0", "invalid", "1_000", "+1", "1e2"].map(|qty| json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":qty,"trde_tp":"0","ord_uv":"100"}))
);

rejects_before_io!(
    domestic_supplied_price_must_be_positive,
    kt10000,
    Kt10000Request,
    ["0", "-1", "invalid", "1_000", "+1.25", "1E2", "1..5"].map(|price| json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","ord_uv":price}))
);

rejects_before_io!(
    modification_quantity_rejects_fractional_and_negative,
    kt10002,
    Kt10002Request,
    ["-1", "0.5", "-0", "+0", "1_0"].map(|qty| json!({"dmst_stex_tp":"KRX","orig_ord_no":"0000001","stk_cd":"005930","mdfy_qty":qty,"mdfy_uv":"100"}))
);

rejects_before_io!(
    required_modification_price_rejects_zero,
    kt10002,
    Kt10002Request,
    [
        json!({"dmst_stex_tp":"KRX","orig_ord_no":"0000001","stk_cd":"005930","mdfy_qty":"0","mdfy_uv":"0"})
    ]
);

rejects_before_io!(
    cancel_quantity_rejects_negative_fractional_and_overlong,
    kt10003,
    Kt10003Request,
    ["-1", "-0", "0.5", "1000000000000"].map(
        |qty| json!({"dmst_stex_tp":"KRX","orig_ord_no":"0000001","stk_cd":"005930","cncl_qty":qty})
    )
);

rejects_before_io!(
    required_text_and_optional_price_length_fail_before_io,
    kt10000,
    Kt10000Request,
    [
        json!({"dmst_stex_tp":"KRX","stk_cd":"","ord_qty":"1","trde_tp":"0"}),
        json!({"dmst_stex_tp":"KRX","stk_cd":" ","ord_qty":"1","trde_tp":"0"}),
        json!({"dmst_stex_tp":"KRX","stk_cd":"ABCDEFGHIJKLM","ord_qty":"1","trde_tp":"0"}),
        json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","ord_uv":"1000000000000"}),
    ]
);

rejects_before_io!(
    live_us_limit_and_stop_conditions_reject_missing_inputs,
    ust20001,
    Ust20001Request,
    [
        json!({"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"00"}),
        json!({"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"00","ord_uv":""}),
        json!({"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"03","ord_uv":"1.25"}),
        json!({"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"35"}),
        json!({"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"35","stop_pric":""}),
        json!({"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"34","ord_uv":"1.25"}),
        json!({"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"35","stop_pric":"0"}),
    ]
);

rejects_before_io!(
    reservation_calendar_and_ordered_range_reject_before_io,
    ust21200,
    Ust21200Request,
    [
        ("20260229", "20260301"),
        ("20261001", "20261301"),
        ("20260431", "20260501"),
        ("20261022", "20261021"),
        ("2026A001", "20270101"),
    ].map(|(start,end)| json!({"rsrv_ord_tp":"2","rsrv_strt_dt":start,"rsrv_end_dt":end,"stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"00"}))
);

rejects_before_io!(
    reservation_sell_stop_price_is_required,
    ust21201,
    Ust21201Request,
    [
        json!({"rsrv_ord_tp":"1","stex_tp":"NY","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"35"}),
        json!({"rsrv_ord_tp":"1","stex_tp":"NY","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"34","ord_uv":"1.25","stop_pric":""}),
    ]
);

rejects_before_io!(
    reservation_cancel_rejects_invalid_calendar_date,
    ust21203,
    Ust21203Request,
    [json!({"rsrv_dt":"20260229","rsrv_ord_no":"000000024681","stex_tp":"ND","stk_cd":"SYNTH"})]
);

rejects_before_io!(
    reservation_day_query_rejects_invalid_calendar_date,
    ust21204,
    Ust21204Request,
    [json!({"rsrv_ord_tp":"0","ord_send_dt":"20260229"})]
);

rejects_before_io!(
    reservation_history_query_rejects_invalid_dates_and_reversed_range,
    ust21205,
    Ust21205Request,
    [
        json!({"fr_rsrv_dt":"20260229","to_rsrv_dt":"20260301"}),
        json!({"fr_rsrv_dt":"20260401","to_rsrv_dt":"20260431"}),
        json!({"fr_rsrv_dt":"20261022","to_rsrv_dt":"20261021"}),
    ]
);

rejects_before_io!(
    credit_33_requires_a_real_loan_date_and_99_validates_supplied_date,
    kt10007,
    Kt10007Request,
    [
        json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","crd_deal_tp":"33"}),
        json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","crd_deal_tp":"33","crd_loan_dt":""}),
        json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","crd_deal_tp":"33","crd_loan_dt":"20260229"}),
        json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0","crd_deal_tp":"99","crd_loan_dt":"20260229"}),
    ]
);

// 시작일과 종료일이 모두 윤년 2월 29일이면 모의 전송 한 번 확인
// 선택값을 생략하거나 빈 값으로 보낸 경우에도 모의 전송 한 번 확인
#[tokio::test]
async fn reservation_valid_calendar_and_optional_boundaries_are_sent_once() {
    for dates in [
        json!({"rsrv_strt_dt":"20280229","rsrv_end_dt":"20280229"}),
        json!({}),
        json!({"rsrv_strt_dt":"","rsrv_end_dt":"","ord_uv":""}),
    ] {
        let mut body =
            json!({"rsrv_ord_tp":"2","stex_tp":"ND","stk_cd":"SYNTH","ord_qty":"1","trde_tp":"00"});
        body.as_object_mut()
            .unwrap()
            .extend(dates.as_object().unwrap().clone());
        let request: Ust21200Request =
            serde_json::from_value(body.clone()).unwrap_or_else(|error| panic!("{body} {error}"));
        let mock = Mock::default();
        fixture(
            &mock,
            json!({"return_code":0,"rsrv_ord_no":"000000024681"}),
            200,
        );
        client(mock.clone(), WritePolicy::ExplicitOptIn)
            .ust21200(&request)
            .await
            .unwrap_or_else(|error| panic!("{body} {error}"));
        let sent = mock.requests.lock().unwrap();
        assert_eq!(sent.len(), 1, "{body}");
        assert_eq!(sent[0].body, body, "{body}");
    }
}

// 융자합은 대출일 생략과 빈 값 허용
// 융자는 유효한 윤년 날짜로 한 번 전송
#[tokio::test]
async fn credit_valid_loan_date_boundaries_are_sent_once() {
    for credit in [
        json!({"crd_deal_tp":"99"}),
        json!({"crd_deal_tp":"99","crd_loan_dt":""}),
        json!({"crd_deal_tp":"33","crd_loan_dt":"20280229"}),
    ] {
        let mut body = json!({"dmst_stex_tp":"KRX","stk_cd":"005930","ord_qty":"1","trde_tp":"0"});
        body.as_object_mut()
            .unwrap()
            .extend(credit.as_object().unwrap().clone());
        let request: Kt10007Request =
            serde_json::from_value(body.clone()).unwrap_or_else(|error| panic!("{body} {error}"));
        let mock = Mock::default();
        fixture(&mock, json!({"return_code":0,"ord_no":"0002468"}), 200);
        client(mock.clone(), WritePolicy::ExplicitOptIn)
            .kt10007(&request)
            .await
            .unwrap_or_else(|error| panic!("{body} {error}"));
        let sent = mock.requests.lock().unwrap();
        assert_eq!(sent.len(), 1, "{body}");
        assert_eq!(sent[0].body, body, "{body}");
    }
}

// 잔량 전체 취소를 뜻하는 0과 수량 필드의 12자리 경계값을 원래 문자열로 전송
#[tokio::test]
async fn cancel_zero_and_maximum_field_length_are_sent_once() {
    for qty in ["0", "999999999999"] {
        let body = json!({"dmst_stex_tp":"KRX","orig_ord_no":"0000001","stk_cd":"ABCDEFGHIJKL","cncl_qty":qty});
        let request: Kt10003Request =
            serde_json::from_value(body.clone()).unwrap_or_else(|error| panic!("{body} {error}"));
        let mock = Mock::default();
        fixture(
            &mock,
            json!({"return_code":0,"cncl_qty":"+00000000002"}),
            200,
        );
        client(mock.clone(), WritePolicy::ExplicitOptIn)
            .kt10003(&request)
            .await
            .unwrap_or_else(|error| panic!("{body} {error}"));
        let sent = mock.requests.lock().unwrap();
        assert_eq!(sent.len(), 1, "{body}");
        assert_eq!(sent[0].body, body, "{body}");
    }
}

macro_rules! read_case {
    ($id:ident, $request:ident, $path:literal, $body:expr, { $($field:ident),+ $(,)? }) => {
        // 가이드 표의 행 필드를 모두 타입에 담고 미지 필드와 원본 응답을 보존
        #[tokio::test]
        async fn $id() {
            let body = $body;
            let request: $request = serde_json::from_value(body.clone()).unwrap();
            let mock = Mock::default();
            let mut row = json!({"future": "kept"});
            $(row[stringify!($field)] = json!(concat!("원본 ", stringify!($field)));)+
            let response = json!({"return_code":0,"result_list":[row]});
            fixture(&mock, response.clone(), 200);

            let pages = client(mock.clone(), WritePolicy::Deny)
                .$id(&request)
                .await
                .unwrap();

            assert_eq!(pages.len(), 1);
            assert_eq!(pages[0].raw, response);
            let row = &pages[0].typed.result_list.as_ref().unwrap()[0];
            $(
                assert_eq!(row.$field.as_deref(), Some(concat!("원본 ", stringify!($field))), stringify!($field));
            )+
            assert_eq!(serde_json::to_value(&row.extra).unwrap(), json!({"future":"kept"}));
            let sent = mock.requests.lock().unwrap();
            assert_eq!(sent.len(), 1);
            assert_eq!(sent[0].body, body);
            assert_eq!(sent[0].api_id, stringify!($id));
            assert_eq!(sent[0].path, $path);
        }
    };
}

write_case!(
    kt03311,
    Kt03311Request,
    json!({"rsrv_ord_tp": "2", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "KRX", "ord_uv": "100", "strt_dt": "20261229", "end_dt": "20261231"}),
    "/api/dostk/ordr",
    { rgst_dt: "20261229", rgst_seq: "0000012" }
);

write_case!(
    kt03312,
    Kt03312Request,
    json!({"rsrv_ord_tp": "1", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "NXT"}),
    "/api/dostk/ordr",
    { rgst_dt: "20261229", rgst_seq: "0000012" }
);

impl WriteFixture for Kt03313Request {
    fn body() -> Value {
        json!({"ord_dt":"20261230","rgst_dt":"20261229","rgst_seq":"0000012","rsrv_ord_tp":"1"})
    }
}

// 응답 본문 필드가 문서에 없는 예약 취소도 기본 거부하고 명시적 허용 시에만 한 번 전송
#[tokio::test]
async fn kt03313() {
    let body = Kt03313Request::body();
    let request: Kt03313Request = serde_json::from_value(body.clone()).unwrap();
    let mock = Mock::default();
    assert!(matches!(
        Client::new(mock.clone(), ClientOptions::default())
            .unwrap()
            .kt03313(&request)
            .await,
        Err(ClientError::WritesDisabled)
    ));
    assert!(mock.requests.lock().unwrap().is_empty());

    fixture(&mock, json!({"return_code":0,"future":"kept"}), 200);
    let page = client(mock.clone(), WritePolicy::ExplicitOptIn)
        .kt03313(&request)
        .await
        .unwrap();

    assert_eq!(page.typed.extra["future"], "kept");
    let sent = mock.requests.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].body, body);
    assert_eq!(sent[0].api_id, "kt03313");
    assert_eq!(sent[0].path, "/api/dostk/ordr");
}

write_case!(
    kt03315,
    Kt03315Request,
    json!({"rsrv_ord_tp": "1", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "KRX", "crd_deal_tp": "77", "crd_loan_dt": "20261201"}),
    "/api/dostk/ordr",
    { rgst_dt: "20261229", rgst_seq: "0000012" }
);

write_case!(
    kt03316,
    Kt03316Request,
    json!({"rsrv_ord_tp": "1", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "KRX", "crd_deal_tp": "33", "crd_loan_dt": "20261201"}),
    "/api/dostk/ordr",
    { rgst_dt: "20261229", rgst_seq: "0000012" }
);

write_case!(
    kt03320,
    Kt03320Request,
    json!({"rgst_dt": "20261229", "rgst_seq": "0000012", "trde_tp": "00", "stk_cd": "005930", "ord_uv": "100", "orig_rsrv_ord_tp": "1", "dmst_stex_tp": "KRX"}),
    "/api/dostk/ordr",
    { rgst_dt: "20261229", rgst_seq: "0000012" }
);

write_case!(
    kt03321,
    Kt03321Request,
    json!({"rgst_dt": "20261229", "rgst_seq": "0000012", "trde_tp": "00", "stk_cd": "005930", "strt_dt": "20261229", "end_dt": "20270128", "orig_rsrv_ord_tp": "2", "dmst_stex_tp": "KRX"}),
    "/api/dostk/ordr",
    { rgst_dt: "20261229", rgst_seq: "0000012" }
);

write_case!(
    kt14401,
    Kt14401Request,
    json!({"stk_cd": "005930", "ord_amt": "1000"}),
    "/api/dostk/frac",
    { ord_rqst_no: "000000012", ord_dt: "20261229", ord_exct_dt: "20261230", ord_time_tp: "1" }
);

write_case!(
    kt14402,
    Kt14402Request,
    json!({"stk_cd": "005930", "ord_qty": "0.123456"}),
    "/api/dostk/frac",
    { ord_rqst_no: "000000012", ord_dt: "20261229", ord_exct_dt: "20261230", ord_time_tp: "1" }
);

write_case!(
    kt14403,
    Kt14403Request,
    json!({"ord_exct_dt": "20261230", "ord_rqst_no": "000000012", "stk_cd": "005930"}),
    "/api/dostk/frac",
    { filler: "원본" }
);

read_case!(
    kt03317,
    Kt03317Request,
    "/api/dostk/ordr",
    json!({"ord_dt": "20261229", "rsrv_ord_tp": "0", "dmst_stex_tp": "KRX"}),
    {
        rsrv_rgst_dt, ord_dt, stk_cd, rgst_seq, rsrv_ord_tp, stk_nm, ord_no, slby_tp, trde_tp,
        orig_ord_qty, accm_cntr_qty, ord_qty, ord_uv, strt_dt, end_dt, auto_abnd_yn,
        auto_abnd_dt, proc_cntn, crd_deal_tp, crd_loan_dt, inpt_dt, inpt_time, trde_tp_nm,
        rsrv_ord_tp_nm, slby_tp_nm, crd_deal_tp_nm, dmst_stex_tp_nm,
    }
);

read_case!(
    kt03318,
    Kt03318Request,
    "/api/dostk/ordr",
    json!({"base_dt_tp": "0", "qry_tp": "1", "rsrv_ord_tp": "0", "dmst_stex_tp": "NXT", "base_dt": "20261229"}),
    {
        rsrv_rgst_dt, rgst_seq, rsrv_ord_tp, slby_tp, trde_tp, crd_deal_tp, crd_loan_dt,
        stk_cd, stk_nm, orig_ord_qty, orig_ord_uv, strt_dt, end_dt, accm_cntr_qty,
        abnd_work_time, ord_qty, ord_uv, proc_cntn, ord_dt, rgst_dt, trde_tp_nm,
        rsrv_ord_tp_nm, slby_tp_nm, crd_deal_tp_nm, dmst_stex_tp,
    }
);

read_case!(
    ka14640,
    Ka14640Request,
    "/api/dostk/frac",
    json!({"mrkt_tp": "%"}),
    {
        stk_cd, stk_nm, cur_prc, flu_rt, trde_qty, pred_pre_sig, pred_pre, jm_sosuyn,
    }
);

read_case!(
    kt14404,
    Kt14404Request,
    "/api/dostk/frac",
    json!({"fr_ord_dt": "20261201", "to_ord_dt": "20261229", "slby_tp": "%", "cncl_yn": "%", "mrkt_deal_tp": "%", "cntr_yn": "%", "dcpn_proc_tp": "%"}),
    {
        cntr_dt, ord_dt, ord_no, stk_cd, stk_nm, slby_tp, slby_tp_nm, ord_amt, ord_qty,
        rqst_base_pric, cntr_qty, cntr_uv, cntr_amt, cmsn, tax, cntr_time, ord_time,
        ord_exct_time, cncl_yn, cncl_yn_nm, dcpn_proc_yn, dcpn_proc_yn_nm, proc_cntn,
        ord_time_tp,
    }
);

read_case!(
    kt14405,
    Kt14405Request,
    "/api/dostk/frac",
    json!({"slby_tp": "1", "stk_cd": "005930"}),
    {
        ord_dt, ord_exct_dt, ord_rqst_no, stk_cd, stk_nm, slby_tp, slby_tp_nm, ord_amt,
        ord_qty, ord_uv, proc_tp_nm, proc_cntn, dcpn_proc_tp, ord_time, ord_time_tp,
    }
);

read_case!(
    kt14407,
    Kt14407Request,
    "/api/dostk/frac",
    json!({"qry_tp": "0"}),
    {
        stk_cd, stk_nm, real_qty, sell_alowq, qty, pred_sellq, pred_buyq, tdy_sellq, tdy_buyq,
        avg_prc, cur_prc, est_lspft, est_ratio, book_amt2, est_amt, cmsn, tax, pl_prch_prc,
        pred_net_trde_qty, tdy_net_trde_qty, cnvt_frcs_qty,
    }
);

read_case!(
    kt14430,
    Kt14430Request,
    "/api/dostk/frac",
    json!({"qry_fr_dt": "20261201", "qry_to_dt": "20261229", "stat_tp": "%"}),
    {
        rqst_dt, rqst_time, seq, stat_tp, stk_cd, stk_nm, cnvt_rqst_qty, cnvt_dt, cnvt_time,
    }
);

// 목록이 없는 소수점 조회는 문서의 스칼라 필드와 원본 부호·선행 0을 보존
#[tokio::test]
async fn kt14406() {
    let mock = Mock::default();
    let body = json!({"slby_tp":"1","stk_cd":"005930"});
    fixture(
        &mock,
        json!({"return_code":0,"buy_alowa":"000000001000","sell_alowq":"+0000.123456"}),
        200,
    );
    let request: Kt14406Request = serde_json::from_value(body.clone()).unwrap();

    let pages = client(mock.clone(), WritePolicy::Deny)
        .kt14406(&request)
        .await
        .unwrap();

    assert_eq!(pages[0].typed.buy_alowa.as_deref(), Some("000000001000"));
    assert_eq!(pages[0].typed.sell_alowq.as_deref(), Some("+0000.123456"));
    let sent = mock.requests.lock().unwrap();
    assert_eq!(
        (sent[0].api_id, sent[0].path),
        ("kt14406", "/api/dostk/frac")
    );
    assert_eq!(sent[0].body, body);
}

// 종목코드를 생략한 소수점 주문 가능 여부 조회는 빈 본문 전송
#[tokio::test]
async fn kt14641() {
    let mock = Mock::default();
    fixture(&mock, json!({"return_code":0,"dcpn_ord_alow_yn":"Y"}), 200);

    let pages = client(mock.clone(), WritePolicy::Deny)
        .kt14641(&Kt14641Request { stk_cd: None })
        .await
        .unwrap();

    assert_eq!(pages[0].typed.dcpn_ord_alow_yn.as_deref(), Some("Y"));
    let sent = mock.requests.lock().unwrap();
    assert_eq!(
        (sent[0].api_id, sent[0].path),
        ("kt14641", "/api/dostk/frac")
    );
    assert_eq!(sent[0].body, json!({}));
}

// 목록을 생략해도 소수점 잔고의 합계 네 필드를 타입에 보존
#[test]
fn fractional_balance_totals_are_typed() {
    let response: Kt14407Response = serde_json::from_value(json!({
        "tot_est_amt":"0001","tot_book_amt2":"0002","tot_lspft":"-0003","tot_lspft_ratio":"-0.04"
    }))
    .unwrap();
    assert_eq!(response.tot_est_amt.as_deref(), Some("0001"));
    assert_eq!(response.tot_book_amt2.as_deref(), Some("0002"));
    assert_eq!(response.tot_lspft.as_deref(), Some("-0003"));
    assert_eq!(response.tot_lspft_ratio.as_deref(), Some("-0.04"));
    assert!(response.result_list.is_none());
}

// 정상 요청에서 한 필드만 바꿔 다른 검증이 실패 원인을 가리지 않도록 구성
fn invalid_fields<const N: usize>(body: Value, cases: [(&str, &str); N]) -> [Value; N] {
    cases.map(|(field, value)| {
        let mut invalid = body.clone();
        invalid[field] = json!(value);
        invalid
    })
}

rejects_before_io!(
    domestic_reservation_checks_codes_and_period,
    kt03311,
    Kt03311Request,
    [
        json!({"rsrv_ord_tp": "1", "trde_tp": "01", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "KRX"}),
        json!({"rsrv_ord_tp": "1", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "SOR"}),
        json!({"rsrv_ord_tp": "1", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1.5", "dmst_stex_tp": "KRX"}),
        json!({"rsrv_ord_tp": "2", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "KRX", "ord_uv": "100", "strt_dt": "20261229"}),
        json!({"rsrv_ord_tp": "2", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "KRX", "ord_uv": "100", "strt_dt": "20270101", "end_dt": "20261231"}),
    ]
);

rejects_before_io!(
    reservation_sell_checks_codes_quantity_and_dates,
    kt03312,
    Kt03312Request,
    invalid_fields(
        json!({"rsrv_ord_tp":"1","trde_tp":"00","stk_cd":"005930","ord_qty":"1","dmst_stex_tp":"NXT"}),
        [
            ("rsrv_ord_tp", "0"),
            ("trde_tp", "01"),
            ("dmst_stex_tp", "SOR"),
            ("stk_cd", ""),
            ("ord_qty", "1.5"),
            ("ord_uv", "0"),
            ("end_dt", "20260229"),
        ],
    )
);

rejects_before_io!(
    reservation_cancel_checks_type_dates_and_sequence,
    kt03313,
    Kt03313Request,
    invalid_fields(
        json!({"ord_dt":"20261230","rgst_dt":"20261229","rgst_seq":"1","rsrv_ord_tp":"1"}),
        [
            ("rsrv_ord_tp", "0"),
            ("ord_dt", "20260229"),
            ("rgst_dt", "20260229"),
            ("rgst_seq", ""),
        ],
    )
);

#[tokio::test]
async fn credit_reservation_buy_03_allows_omitted_loan_date() {
    let body = json!({
        "rsrv_ord_tp":"1", "trde_tp":"00", "crd_deal_tp":"03",
        "stk_cd":"005930", "ord_qty":"1", "dmst_stex_tp":"KRX"
    });
    let request: Kt03315Request = serde_json::from_value(body.clone()).unwrap();
    let mock = Mock::default();
    fixture(&mock, json!({"return_code":0}), 200);

    client(mock.clone(), WritePolicy::ExplicitOptIn)
        .kt03315(&request)
        .await
        .unwrap();

    let sent = mock.requests.lock().unwrap();
    assert_eq!(sent.len(), 1);
    assert_eq!(sent[0].body, body);
}

rejects_before_io!(
    credit_reservation_requires_loan_date_for_77,
    kt03315,
    Kt03315Request,
    [
        json!({"rsrv_ord_tp": "1", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "KRX", "crd_deal_tp": "77"}),
        json!({"rsrv_ord_tp": "1", "trde_tp": "00", "stk_cd": "005930", "ord_qty": "1", "dmst_stex_tp": "KRX", "crd_deal_tp": "33"}),
    ]
);

rejects_before_io!(
    credit_reservation_sell_checks_codes_and_loan_date,
    kt03316,
    Kt03316Request,
    invalid_fields(
        json!({"rsrv_ord_tp":"1","trde_tp":"00","stk_cd":"005930","ord_qty":"1","dmst_stex_tp":"KRX","crd_deal_tp":"33","crd_loan_dt":"20261201"}),
        [
            ("rsrv_ord_tp", "0"),
            ("trde_tp", "01"),
            ("dmst_stex_tp", "SOR"),
            ("stk_cd", ""),
            ("ord_qty", "0"),
            ("crd_deal_tp", "77"),
            ("crd_loan_dt", ""),
            ("crd_loan_dt", "20260229"),
            ("strt_dt", "20260229"),
        ],
    )
);

rejects_before_io!(
    credit_reservation_sell_88_requires_valid_loan_date,
    kt03316,
    Kt03316Request,
    ["", "20260229"].map(|date| json!({
        "rsrv_ord_tp":"1", "trde_tp":"00", "crd_deal_tp":"88", "crd_loan_dt":date,
        "stk_cd":"005930", "ord_qty":"1", "dmst_stex_tp":"KRX"
    }))
);

#[test]
fn credit_reservation_sell_88_accepts_valid_loan_date() {
    let request: Kt03316Request = serde_json::from_value(json!({
        "rsrv_ord_tp":"1", "trde_tp":"00", "crd_deal_tp":"88", "crd_loan_dt":"20261201",
        "stk_cd":"005930", "ord_qty":"1", "dmst_stex_tp":"KRX"
    }))
    .unwrap();
    request.validate().unwrap();
}

rejects_before_io!(
    reservation_price_change_checks_codes_and_required_values,
    kt03320,
    Kt03320Request,
    invalid_fields(
        json!({"rgst_dt":"20261229","rgst_seq":"1","trde_tp":"00","stk_cd":"005930","ord_uv":"100","orig_rsrv_ord_tp":"1","dmst_stex_tp":"KRX"}),
        [
            ("rgst_dt", "20260229"),
            ("rgst_seq", ""),
            ("trde_tp", "03"),
            ("stk_cd", ""),
            ("ord_uv", "0"),
            ("orig_rsrv_ord_tp", "0"),
            ("dmst_stex_tp", "SOR"),
        ],
    )
);

rejects_before_io!(
    reservation_end_date_change_is_for_period_orders,
    kt03321,
    Kt03321Request,
    [
        json!({"rgst_dt": "20261229", "rgst_seq": "1", "trde_tp": "05", "stk_cd": "005930", "strt_dt": "20261229", "end_dt": "20261231", "orig_rsrv_ord_tp": "2", "dmst_stex_tp": "KRX"}),
        json!({"rgst_dt": "20261229", "rgst_seq": "1", "trde_tp": "00", "stk_cd": "005930", "strt_dt": "20261229", "end_dt": "20261231", "orig_rsrv_ord_tp": "1", "dmst_stex_tp": "KRX"}),
        json!({"rgst_dt": "20261229", "rgst_seq": "1", "trde_tp": "00", "stk_cd": "005930", "strt_dt": "20261231", "end_dt": "20261229", "orig_rsrv_ord_tp": "2", "dmst_stex_tp": "KRX"}),
        json!({"rgst_dt": "20261229", "rgst_seq": "1", "trde_tp": "00", "stk_cd": "005930", "strt_dt": "20261229", "end_dt": "20270129", "orig_rsrv_ord_tp": "2", "dmst_stex_tp": "KRX"}),
    ]
);

rejects_before_io!(
    reservation_day_checks_date_type_and_exchange,
    kt03317,
    Kt03317Request,
    invalid_fields(
        json!({"ord_dt":"20261229","rsrv_ord_tp":"0","dmst_stex_tp":"KRX"}),
        [
            ("ord_dt", "20260229"),
            ("rsrv_ord_tp", "4"),
            ("dmst_stex_tp", "SOR")
        ],
    )
);

rejects_before_io!(
    reservation_history_checks_codes_and_supplied_date,
    kt03318,
    Kt03318Request,
    invalid_fields(
        json!({"base_dt_tp":"0","qry_tp":"1","rsrv_ord_tp":"0","dmst_stex_tp":"NXT"}),
        [
            ("base_dt_tp", "2"),
            ("qry_tp", "2"),
            ("rsrv_ord_tp", "4"),
            ("dmst_stex_tp", "SOR"),
            ("base_dt", "20260229"),
        ],
    )
);

rejects_before_io!(
    fractional_buy_amount_is_a_positive_whole_number,
    kt14401,
    Kt14401Request,
    [
        json!({"stk_cd": "005930", "ord_amt": "0"}),
        json!({"stk_cd": "005930", "ord_amt": "1000.5"}),
        json!({"stk_cd": "005930", "ord_amt": "1_000"}),
    ]
);

rejects_before_io!(
    fractional_sell_quantity_is_positive,
    kt14402,
    Kt14402Request,
    [
        json!({"stk_cd": "005930", "ord_qty": "0"}),
        json!({"stk_cd": "005930", "ord_qty": "-0.1"}),
        json!({"stk_cd": "005930", "ord_qty": "+0.1"}),
    ]
);

rejects_before_io!(
    fractional_cancel_requires_execution_date_request_number_and_stock,
    kt14403,
    Kt14403Request,
    invalid_fields(
        json!({"ord_exct_dt":"20261230","ord_rqst_no":"000000012","stk_cd":"005930"}),
        [
            ("ord_exct_dt", "20260229"),
            ("ord_rqst_no", ""),
            ("stk_cd", "")
        ],
    )
);

rejects_before_io!(
    fractional_stocks_require_market_code,
    ka14640,
    Ka14640Request,
    ["", "2"].map(|market| json!({"mrkt_tp":market}))
);

rejects_before_io!(
    fractional_executions_check_the_period,
    kt14404,
    Kt14404Request,
    [
        json!({"fr_ord_dt": "20261230", "to_ord_dt": "20261229", "slby_tp": "%", "cncl_yn": "%", "mrkt_deal_tp": "%", "cntr_yn": "%", "dcpn_proc_tp": "%"}),
    ]
);

rejects_before_io!(
    fractional_open_orders_require_side_code,
    kt14405,
    Kt14405Request,
    ["", "0"].map(|side| json!({"slby_tp":side}))
);

rejects_before_io!(
    fractional_balance_requires_query_code,
    kt14407,
    Kt14407Request,
    ["", "2"].map(|query| json!({"qry_tp":query}))
);

rejects_before_io!(
    fractional_conversion_checks_period_and_status,
    kt14430,
    Kt14430Request,
    invalid_fields(
        json!({"qry_fr_dt":"20261201","qry_to_dt":"20261229","stat_tp":"%"}),
        [
            ("qry_fr_dt", "20260229"),
            ("qry_to_dt", "20261232"),
            ("qry_to_dt", "20261130"),
            ("stat_tp", "3"),
        ],
    )
);
