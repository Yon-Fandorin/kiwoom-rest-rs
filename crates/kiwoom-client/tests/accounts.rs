//! 직접 만든 합성 데이터로 계약 검증
//!
//! 브로커 HTTP 요청이나 인증 정보는 사용하지 않음

#![expect(
    clippy::unwrap_used,
    reason = "테스트에서만 호출하는 보조 함수와 모의 전송"
)]

use std::{
    collections::BTreeMap,
    mem,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use kiwoom_client::{
    ClientError,
    domain::accounts::*,
    rest::{Client, ClientOptions, HttpRequest, HttpResponse, Transport},
};
use serde_json::{Value, json};

#[derive(Clone)]
struct Mock {
    request: Arc<Mutex<Vec<HttpRequest>>>,
    response: Value,
}

#[async_trait]
impl Transport for Mock {
    async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError> {
        self.request.lock().unwrap().push(request);
        Ok(HttpResponse {
            status: 200,
            headers: BTreeMap::new(),
            body: self.response.clone(),
        })
    }
}

fn client(body: Value) -> (Client<Mock>, Arc<Mutex<Vec<HttpRequest>>>) {
    let recorded = Arc::new(Mutex::new(Vec::new()));
    let transport = Mock {
        request: recorded.clone(),
        response: body,
    };
    let options = ClientOptions::default();
    (Client::new(transport, options).unwrap(), recorded)
}

// 전송할 요청을 직접 구성하고 기대 JSON을 역직렬화한 결과와 필드별 대조
macro_rules! checked_request {
    ($wire:ident, $ty:ident { $($field:ident: $value:expr),* $(,)? }) => {{
        let request = $ty { $($field: $value,)* };
        let decoded: $ty = serde_json::from_value($wire.clone()).unwrap();
        $(assert_eq!(request.$field, decoded.$field, stringify!($field));)*
        request
    }};
}

// 이름이 다른 키만 별도로 지정하고 나머지는 Rust 필드명으로 원본 값 조회
macro_rules! wire_bindings {
    (@key $field:ident) => { stringify!($field) };
    (@key $field:ident => $key:literal) => { $key };
    ($typed:expr, $wire:ident, { $($field:ident $(=> $key:literal)?),* $(,)? }
        $($list:ident { $($column:ident),+ $(,)? })?) => {{
        let response = &$typed;
        $(
            let key = wire_bindings!(@key $field $(=> $key)?);
            assert_eq!(response.$field.as_deref(), Some($wire[key].as_str().unwrap()), "{key}");
        )*
        assert_eq!(response.extra.len(), 2);
        assert_eq!(response.extra["return_code"], $wire["return_code"]);
        assert_eq!(response.extra["unreviewed_marker"], $wire["unreviewed_marker"]);

        $(
            let rows = response.$list.as_ref().unwrap();
            let expected = $wire[stringify!($list)].as_array().unwrap();
            assert_eq!(rows.len(), expected.len(), stringify!($list));
            for (row, raw) in rows.iter().zip(expected) {
                $(
                    let key = stringify!($column);
                    assert_eq!(row.$column.as_deref(), Some(raw[key].as_str().unwrap()), "{key}");
                )+
                assert_eq!(row.extra.len(), 1);
                assert_eq!(row.extra["unreviewed_row_marker"], raw["unreviewed_row_marker"]);
            }
        )?
    }};
}

// 시작과 끝이 같으면 허용하고 두 값을 맞바꿔 역순이 되면 거부
macro_rules! assert_period_order {
    ($request:ident, $start:ident, $end:ident) => {{
        let mut same = $request.clone();
        same.$end.clone_from(&same.$start);
        assert!(same.validate().is_ok());

        let mut reversed = $request.clone();
        mem::swap(&mut reversed.$start, &mut reversed.$end);
        assert!(matches!(
            reversed.validate(),
            Err(ClientError::InvalidRequest("account start after end"))
        ));
    }};
}

macro_rules! accept_field {
    ($request:ident, $field:ident: [$($value:expr),+ $(,)?]) => {
        for value in [$($value),+] {
            let mut valid = $request.clone();
            valid.$field = value;
            assert!(valid.validate().is_ok(), "{} = {:?}", stringify!($field), valid.$field);
        }
    };
}

// 유효한 요청에서 한 번에 한 필드만 바꿔 거부 여부 확인
macro_rules! reject_fields {
    ($request:ident, $($field:ident: [$($value:expr),+ $(,)?]),+ $(,)?) => {
        $(
            for value in [$($value),+] {
                let mut invalid = $request.clone();
                invalid.$field = value;
                assert!(
                    matches!(invalid.validate(), Err(ClientError::InvalidRequest(reason))
                        if reason != "account start after end"),
                    "{} = {:?} 입력에서 필드 오류 예상",
                    stringify!($field),
                    invalid.$field
                );
            }
        )+
    };
}

#[tokio::test]
async fn mock_ka00001_contract() {
    let wire_request = json!({});
    let request: Ka00001Request = serde_json::from_value(wire_request.clone()).unwrap();
    let body: Value = serde_json::from_str(
        r#"{"acctNo": "  -0000.00 ", "return_code": 0, "unreviewed_marker": "preserved"}"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka00001(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { acct_no => "acctNo" });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka00001");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);
}

#[tokio::test]
async fn mock_ka01690_contract() {
    let wire_request = json!({"qry_dt": "20261012"});
    let request = checked_request!(
        wire_request,
        Ka01690Request {
            qry_dt: "20261012".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "dt": "  -0000.00 ",
            "tot_buy_amt": "  -0001.00 ",
            "tot_evlt_amt": "  -0002.00 ",
            "tot_evltv_prft": "  -0003.00 ",
            "tot_prft_rt": "  -0004.00 ",
            "dbst_bal": "  -0005.00 ",
            "day_stk_asst": "  -0006.00 ",
            "buy_wght": "  -0007.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "day_bal_rt": [
                {
                    "cur_prc": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "stk_nm": "  +0002.00 ",
                    "rmnd_qty": "  +0003.00 ",
                    "buy_uv": "  +0004.00 ",
                    "buy_wght": "  +0005.00 ",
                    "evltv_prft": "  +0006.00 ",
                    "prft_rt": "  +0007.00 ",
                    "evlt_amt": "  +0008.00 ",
                    "evlt_wght": "  +0009.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka01690(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        dt, tot_buy_amt, tot_evlt_amt, tot_evltv_prft, tot_prft_rt, dbst_bal, day_stk_asst,
        buy_wght,
    } day_bal_rt {
        cur_prc, stk_cd, stk_nm, rmnd_qty, buy_uv, buy_wght, evltv_prft, prft_rt, evlt_amt,
        evlt_wght,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka01690");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        qry_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_ka10072_contract() {
    let wire_request = json!({"stk_cd": "005930", "strt_dt": "20261012"});
    let request = checked_request!(
        wire_request,
        Ka10072Request {
            stk_cd: Some("005930".into()),
            strt_dt: "20261012".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "dt_stk_div_rlzt_pl": [
                {
                    "stk_nm": "  +0000.00 ",
                    "cntr_qty": "  +0001.00 ",
                    "buy_uv": "  +0002.00 ",
                    "cntr_pric": "  +0003.00 ",
                    "tdy_sel_pl": "  +0004.00 ",
                    "pl_rt": "  +0005.00 ",
                    "stk_cd": "  +0006.00 ",
                    "tdy_trde_cmsn": "  +0007.00 ",
                    "tdy_trde_tax": "  +0008.00 ",
                    "wthd_alowa": "  +0009.00 ",
                    "loan_dt": "  +00010.00 ",
                    "crd_tp": "  +00011.00 ",
                    "stk_cd_1": "  +00012.00 ",
                    "tdy_sel_pl_1": "  +00013.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10072(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} dt_stk_div_rlzt_pl {
        stk_nm, cntr_qty, buy_uv, cntr_pric, tdy_sel_pl, pl_rt, stk_cd, tdy_trde_cmsn,
        tdy_trde_tax, wthd_alowa, loan_dt, crd_tp, stk_cd_1, tdy_sel_pl_1,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10072");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    accept_field!(request, stk_cd: [None, Some("A12345".into())]);
    reject_fields!(request,
        stk_cd: [Some("".into()), Some("      ".into()), Some("12345".into()), Some("X".repeat(7))],
        strt_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_ka10073_contract() {
    let wire_request = json!({"stk_cd": "005930", "strt_dt": "20261012", "end_dt": "20261013"});
    let request = checked_request!(
        wire_request,
        Ka10073Request {
            stk_cd: Some("005930".into()),
            strt_dt: "20261012".into(),
            end_dt: "20261013".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "dt_stk_rlzt_pl": [
                {
                    "dt": "  +0000.00 ",
                    "tdy_htssel_cmsn": "  +0001.00 ",
                    "stk_nm": "  +0002.00 ",
                    "cntr_qty": "  +0003.00 ",
                    "buy_uv": "  +0004.00 ",
                    "cntr_pric": "  +0005.00 ",
                    "tdy_sel_pl": "  +0006.00 ",
                    "pl_rt": "  +0007.00 ",
                    "stk_cd": "  +0008.00 ",
                    "tdy_trde_cmsn": "  +0009.00 ",
                    "tdy_trde_tax": "  +00010.00 ",
                    "wthd_alowa": "  +00011.00 ",
                    "loan_dt": "  +00012.00 ",
                    "crd_tp": "  +00013.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10073(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} dt_stk_rlzt_pl {
        dt, tdy_htssel_cmsn, stk_nm, cntr_qty, buy_uv, cntr_pric, tdy_sel_pl, pl_rt, stk_cd,
        tdy_trde_cmsn, tdy_trde_tax, wthd_alowa, loan_dt, crd_tp,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10073");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, strt_dt, end_dt);
    accept_field!(request, stk_cd: [None, Some("A12345".into())]);
    reject_fields!(request,
        stk_cd: [Some("".into()), Some("      ".into()), Some("12345".into()), Some("X".repeat(7))],
        strt_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        end_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_ka10074_contract() {
    let wire_request = json!({"strt_dt": "20261012", "end_dt": "20261013"});
    let request = checked_request!(
        wire_request,
        Ka10074Request {
            strt_dt: "20261012".into(),
            end_dt: "20261013".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_buy_amt": "  -0000.00 ",
            "tot_sell_amt": "  -0001.00 ",
            "rlzt_pl": "  -0002.00 ",
            "trde_cmsn": "  -0003.00 ",
            "trde_tax": "  -0004.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "dt_rlzt_pl": [
                {
                    "dt": "  +0000.00 ",
                    "buy_amt": "  +0001.00 ",
                    "sell_amt": "  +0002.00 ",
                    "tdy_sel_pl": "  +0003.00 ",
                    "tdy_trde_cmsn": "  +0004.00 ",
                    "tdy_trde_tax": "  +0005.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10074(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tot_buy_amt, tot_sell_amt, rlzt_pl, trde_cmsn, trde_tax,
    } dt_rlzt_pl {
        dt, buy_amt, sell_amt, tdy_sel_pl, tdy_trde_cmsn, tdy_trde_tax,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10074");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, strt_dt, end_dt);
    reject_fields!(request,
        strt_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        end_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_ka10075_contract() {
    let wire_request =
        json!({"all_stk_tp": "1", "trde_tp": "2", "stk_cd": "005930", "stex_tp": "0"});
    let request = checked_request!(
        wire_request,
        Ka10075Request {
            all_stk_tp: "1".into(),
            trde_tp: "2".into(),
            stk_cd: Some("005930".into()),
            stex_tp: "0".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "oso": [
                {
                    "acnt_no": "  +0000.00 ",
                    "ord_no": "  +0001.00 ",
                    "mang_empno": "  +0002.00 ",
                    "stk_cd": "  +0003.00 ",
                    "tsk_tp": "  +0004.00 ",
                    "ord_stt": "  +0005.00 ",
                    "stk_nm": "  +0006.00 ",
                    "ord_qty": "  +0007.00 ",
                    "ord_pric": "  +0008.00 ",
                    "oso_qty": "  +0009.00 ",
                    "cntr_tot_amt": "  +00010.00 ",
                    "orig_ord_no": "  +00011.00 ",
                    "io_tp_nm": "  +00012.00 ",
                    "trde_tp": "  +00013.00 ",
                    "tm": "  +00014.00 ",
                    "cntr_no": "  +00015.00 ",
                    "cntr_pric": "  +00016.00 ",
                    "cntr_qty": "  +00017.00 ",
                    "cur_prc": "  +00018.00 ",
                    "sel_bid": "  +00019.00 ",
                    "buy_bid": "  +00020.00 ",
                    "unit_cntr_pric": "  +00021.00 ",
                    "unit_cntr_qty": "  +00022.00 ",
                    "tdy_trde_cmsn": "  +00023.00 ",
                    "tdy_trde_tax": "  +00024.00 ",
                    "ind_invsr": "  +00025.00 ",
                    "stex_tp": "  +00026.00 ",
                    "stex_tp_txt": "  +00027.00 ",
                    "sor_yn": "  +00028.00 ",
                    "stop_pric": "  +00029.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10075(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} oso {
        acnt_no, ord_no, mang_empno, stk_cd, tsk_tp, ord_stt, stk_nm, ord_qty, ord_pric,
        oso_qty, cntr_tot_amt, orig_ord_no, io_tp_nm, trde_tp, tm, cntr_no, cntr_pric,
        cntr_qty, cur_prc, sel_bid, buy_bid, unit_cntr_pric, unit_cntr_qty, tdy_trde_cmsn,
        tdy_trde_tax, ind_invsr, stex_tp, stex_tp_txt, sor_yn, stop_pric,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10075");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    accept_field!(request, stk_cd: [None, Some("A12345".into())]);
    reject_fields!(request,
        all_stk_tp: [" ".into(), "X".repeat(2), "?".into()],
        trde_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_cd: [Some("".into()), Some("      ".into()), Some("12345".into()), Some("X".repeat(7))],
        stex_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_ka10076_contract() {
    let wire_request = json!({
        "stk_cd": "005930",
        "qry_tp": "1",
        "sell_tp": "2",
        "ord_no": "0000001",
        "stex_tp": "0"
    });
    let request = checked_request!(
        wire_request,
        Ka10076Request {
            stk_cd: Some("005930".into()),
            qry_tp: "1".into(),
            sell_tp: "2".into(),
            ord_no: Some("0000001".into()),
            stex_tp: "0".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "cntr": [
                {
                    "ord_no": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "io_tp_nm": "  +0002.00 ",
                    "ord_pric": "  +0003.00 ",
                    "ord_qty": "  +0004.00 ",
                    "cntr_pric": "  +0005.00 ",
                    "cntr_qty": "  +0006.00 ",
                    "oso_qty": "  +0007.00 ",
                    "tdy_trde_cmsn": "  +0008.00 ",
                    "tdy_trde_tax": "  +0009.00 ",
                    "ord_stt": "  +00010.00 ",
                    "trde_tp": "  +00011.00 ",
                    "orig_ord_no": "  +00012.00 ",
                    "ord_tm": "  +00013.00 ",
                    "stk_cd": "  +00014.00 ",
                    "stex_tp": "  +00015.00 ",
                    "stex_tp_txt": "  +00016.00 ",
                    "sor_yn": "  +00017.00 ",
                    "stop_pric": "  +00018.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10076(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} cntr {
        ord_no, stk_nm, io_tp_nm, ord_pric, ord_qty, cntr_pric, cntr_qty, oso_qty,
        tdy_trde_cmsn, tdy_trde_tax, ord_stt, trde_tp, orig_ord_no, ord_tm, stk_cd, stex_tp,
        stex_tp_txt, sor_yn, stop_pric,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10076");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    accept_field!(request, stk_cd: [None, Some("A12345".into())]);
    reject_fields!(request,
        stk_cd: [Some("".into()), Some("      ".into()), Some("12345".into()), Some("X".repeat(7))],
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
        sell_tp: [" ".into(), "X".repeat(2), "?".into()],
        ord_no: [Some("X".repeat(11))],
        stex_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_ka10077_contract() {
    let wire_request = json!({"stk_cd": "005930"});
    let request = checked_request!(
        wire_request,
        Ka10077Request {
            stk_cd: "005930".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tdy_rlzt_pl": "  -0000.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "tdy_rlzt_pl_dtl": [
                {
                    "stk_nm": "  +0000.00 ",
                    "cntr_qty": "  +0001.00 ",
                    "buy_uv": "  +0002.00 ",
                    "cntr_pric": "  +0003.00 ",
                    "tdy_sel_pl": "  +0004.00 ",
                    "pl_rt": "  +0005.00 ",
                    "tdy_trde_cmsn": "  +0006.00 ",
                    "tdy_trde_tax": "  +0007.00 ",
                    "stk_cd": "  +0008.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10077(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { tdy_rlzt_pl } tdy_rlzt_pl_dtl {
        stk_nm, cntr_qty, buy_uv, cntr_pric, tdy_sel_pl, pl_rt, tdy_trde_cmsn, tdy_trde_tax,
        stk_cd,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10077");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    accept_field!(request, stk_cd: ["A12345".into()]);
    reject_fields!(request,
        stk_cd: [" ".into(), "      ".into(), "12345".into(), "X".repeat(7)],
    );
}

#[tokio::test]
async fn mock_ka10085_contract() {
    let wire_request = json!({"stex_tp": "0"});
    let request = checked_request!(
        wire_request,
        Ka10085Request {
            stex_tp: "0".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "acnt_prft_rt": [
                {
                    "dt": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "stk_nm": "  +0002.00 ",
                    "cur_prc": "  +0003.00 ",
                    "pur_pric": "  +0004.00 ",
                    "pur_amt": "  +0005.00 ",
                    "rmnd_qty": "  +0006.00 ",
                    "tdy_sel_pl": "  +0007.00 ",
                    "tdy_trde_cmsn": "  +0008.00 ",
                    "tdy_trde_tax": "  +0009.00 ",
                    "crd_tp": "  +00010.00 ",
                    "loan_dt": "  +00011.00 ",
                    "setl_remn": "  +00012.00 ",
                    "clrn_alow_qty": "  +00013.00 ",
                    "crd_amt": "  +00014.00 ",
                    "crd_int": "  +00015.00 ",
                    "expr_dt": "  +00016.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10085(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} acnt_prft_rt {
        dt, stk_cd, stk_nm, cur_prc, pur_pric, pur_amt, rmnd_qty, tdy_sel_pl, tdy_trde_cmsn,
        tdy_trde_tax, crd_tp, loan_dt, setl_remn, clrn_alow_qty, crd_amt, crd_int, expr_dt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10085");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        stex_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_ka10088_contract() {
    let wire_request = json!({"ord_no": "0000001"});
    let request = checked_request!(
        wire_request,
        Ka10088Request {
            ord_no: "0000001".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "osop": [
                {
                    "stk_cd": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "ord_no": "  +0002.00 ",
                    "ord_qty": "  +0003.00 ",
                    "ord_pric": "  +0004.00 ",
                    "osop_qty": "  +0005.00 ",
                    "io_tp_nm": "  +0006.00 ",
                    "trde_tp": "  +0007.00 ",
                    "sell_tp": "  +0008.00 ",
                    "cntr_qty": "  +0009.00 ",
                    "ord_stt": "  +00010.00 ",
                    "cur_prc": "  +00011.00 ",
                    "stex_tp": "  +00012.00 ",
                    "stex_tp_txt": "  +00013.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10088(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} osop {
        stk_cd, stk_nm, ord_no, ord_qty, ord_pric, osop_qty, io_tp_nm, trde_tp, sell_tp,
        cntr_qty, ord_stt, cur_prc, stex_tp, stex_tp_txt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10088");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    let full_length = Ka10088Request {
        ord_no: "01234567890123456789".into(),
    };
    assert!(full_length.validate().is_ok());

    reject_fields!(request,
        ord_no: [" ".into(), "X".repeat(21)],
    );
}

#[tokio::test]
async fn mock_ka10170_contract() {
    let wire_request = json!({"base_dt": "20261012", "ottks_tp": "1", "ch_crd_tp": "0"});
    let request = checked_request!(
        wire_request,
        Ka10170Request {
            base_dt: Some("20261012".into()),
            ottks_tp: "1".into(),
            ch_crd_tp: "0".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_sell_amt": "  -0000.00 ",
            "tot_buy_amt": "  -0001.00 ",
            "tot_cmsn_tax": "  -0002.00 ",
            "tot_exct_amt": "  -0003.00 ",
            "tot_pl_amt": "  -0004.00 ",
            "tot_prft_rt": "  -0005.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "tdy_trde_diary": [
                {
                    "stk_nm": "  +0000.00 ",
                    "buy_avg_pric": "  +0001.00 ",
                    "buy_qty": "  +0002.00 ",
                    "sel_avg_pric": "  +0003.00 ",
                    "sell_qty": "  +0004.00 ",
                    "cmsn_alm_tax": "  +0005.00 ",
                    "pl_amt": "  +0006.00 ",
                    "sell_amt": "  +0007.00 ",
                    "buy_amt": "  +0008.00 ",
                    "prft_rt": "  +0009.00 ",
                    "stk_cd": "  +00010.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ka10170(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tot_sell_amt, tot_buy_amt, tot_cmsn_tax, tot_exct_amt, tot_pl_amt, tot_prft_rt,
    } tdy_trde_diary {
        stk_nm, buy_avg_pric, buy_qty, sel_avg_pric, sell_qty, cmsn_alm_tax, pl_amt, sell_amt,
        buy_amt, prft_rt, stk_cd,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ka10170");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        base_dt: [Some("X".repeat(9)), Some("20261399".into())],
        ottks_tp: [" ".into(), "X".repeat(2), "?".into()],
        ch_crd_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt00001_contract() {
    let wire_request = json!({"qry_tp": "2"});
    let request = checked_request!(wire_request, Kt00001Request { qry_tp: "2".into() });
    let body: Value = serde_json::from_str(
        r#"{
            "entr": "  -0000.00 ",
            "profa_ch": "  -0001.00 ",
            "bncr_profa_ch": "  -0002.00 ",
            "nxdy_bncr_sell_exct": "  -0003.00 ",
            "fc_stk_krw_repl_set_amt": "  -0004.00 ",
            "crd_grnta_ch": "  -0005.00 ",
            "crd_grnt_ch": "  -0006.00 ",
            "add_grnt_ch": "  -0007.00 ",
            "etc_profa": "  -0008.00 ",
            "uncl_stk_amt": "  -0009.00 ",
            "shrts_prica": "  -00010.00 ",
            "crd_set_grnta": "  -00011.00 ",
            "chck_ina_amt": "  -00012.00 ",
            "etc_chck_ina_amt": "  -00013.00 ",
            "crd_grnt_ruse": "  -00014.00 ",
            "knx_asset_evltv": "  -00015.00 ",
            "elwdpst_evlta": "  -00016.00 ",
            "crd_ls_rght_frcs_amt": "  -00017.00 ",
            "lvlh_join_amt": "  -00018.00 ",
            "lvlh_trns_alowa": "  -00019.00 ",
            "repl_amt": "  -00020.00 ",
            "remn_repl_evlta": "  -00021.00 ",
            "trst_remn_repl_evlta": "  -00022.00 ",
            "bncr_remn_repl_evlta": "  -00023.00 ",
            "profa_repl": "  -00024.00 ",
            "crd_grnta_repl": "  -00025.00 ",
            "crd_grnt_repl": "  -00026.00 ",
            "add_grnt_repl": "  -00027.00 ",
            "rght_repl_amt": "  -00028.00 ",
            "pymn_alow_amt": "  -00029.00 ",
            "wrap_pymn_alow_amt": "  -00030.00 ",
            "ord_alow_amt": "  -00031.00 ",
            "bncr_buy_alowa": "  -00032.00 ",
            "20stk_ord_alow_amt": "  -00033.00 ",
            "30stk_ord_alow_amt": "  -00034.00 ",
            "40stk_ord_alow_amt": "  -00035.00 ",
            "100stk_ord_alow_amt": "  -00036.00 ",
            "ch_uncla": "  -00037.00 ",
            "ch_uncla_dlfe": "  -00038.00 ",
            "ch_uncla_tot": "  -00039.00 ",
            "crd_int_npay": "  -00040.00 ",
            "int_npay_amt_dlfe": "  -00041.00 ",
            "int_npay_amt_tot": "  -00042.00 ",
            "etc_loana": "  -00043.00 ",
            "etc_loana_dlfe": "  -00044.00 ",
            "etc_loan_tot": "  -00045.00 ",
            "nrpy_loan": "  -00046.00 ",
            "loan_sum": "  -00047.00 ",
            "ls_sum": "  -00048.00 ",
            "crd_grnt_rt": "  -00049.00 ",
            "mdstrm_usfe": "  -00050.00 ",
            "min_ord_alow_yn": "  -00051.00 ",
            "loan_remn_evlt_amt": "  -00052.00 ",
            "dpst_grntl_remn": "  -00053.00 ",
            "sell_grntl_remn": "  -00054.00 ",
            "d1_entra": "  -00055.00 ",
            "d1_slby_exct_amt": "  -00056.00 ",
            "d1_buy_exct_amt": "  -00057.00 ",
            "d1_out_rep_mor": "  -00058.00 ",
            "d1_sel_exct_amt": "  -00059.00 ",
            "d1_pymn_alow_amt": "  -00060.00 ",
            "d2_entra": "  -00061.00 ",
            "d2_slby_exct_amt": "  -00062.00 ",
            "d2_buy_exct_amt": "  -00063.00 ",
            "d2_out_rep_mor": "  -00064.00 ",
            "d2_sel_exct_amt": "  -00065.00 ",
            "d2_pymn_alow_amt": "  -00066.00 ",
            "50stk_ord_alow_amt": "  -00067.00 ",
            "60stk_ord_alow_amt": "  -00068.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "stk_entr_prst": [
                {
                    "crnc_cd": "  +0000.00 ",
                    "fx_entr": "  +0001.00 ",
                    "fc_krw_repl_evlta": "  +0002.00 ",
                    "fc_trst_profa": "  +0003.00 ",
                    "pymn_alow_amt": "  +0004.00 ",
                    "pymn_alow_amt_entr": "  +0005.00 ",
                    "ord_alow_amt_entr": "  +0006.00 ",
                    "fc_uncla": "  +0007.00 ",
                    "fc_ch_uncla": "  +0008.00 ",
                    "dly_amt": "  +0009.00 ",
                    "d1_fx_entr": "  +00010.00 ",
                    "d2_fx_entr": "  +00011.00 ",
                    "d3_fx_entr": "  +00012.00 ",
                    "d4_fx_entr": "  +00013.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00001(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        entr, profa_ch, bncr_profa_ch, nxdy_bncr_sell_exct, fc_stk_krw_repl_set_amt,
        crd_grnta_ch, crd_grnt_ch, add_grnt_ch, etc_profa, uncl_stk_amt, shrts_prica,
        crd_set_grnta, chck_ina_amt, etc_chck_ina_amt, crd_grnt_ruse, knx_asset_evltv,
        elwdpst_evlta, crd_ls_rght_frcs_amt, lvlh_join_amt, lvlh_trns_alowa, repl_amt,
        remn_repl_evlta, trst_remn_repl_evlta, bncr_remn_repl_evlta, profa_repl,
        crd_grnta_repl, crd_grnt_repl, add_grnt_repl, rght_repl_amt, pymn_alow_amt,
        wrap_pymn_alow_amt, ord_alow_amt, bncr_buy_alowa,
        field_20stk_ord_alow_amt => "20stk_ord_alow_amt",
        field_30stk_ord_alow_amt => "30stk_ord_alow_amt",
        field_40stk_ord_alow_amt => "40stk_ord_alow_amt",
        field_100stk_ord_alow_amt => "100stk_ord_alow_amt", ch_uncla, ch_uncla_dlfe,
        ch_uncla_tot, crd_int_npay, int_npay_amt_dlfe, int_npay_amt_tot, etc_loana,
        etc_loana_dlfe, etc_loan_tot, nrpy_loan, loan_sum, ls_sum, crd_grnt_rt, mdstrm_usfe,
        min_ord_alow_yn, loan_remn_evlt_amt, dpst_grntl_remn, sell_grntl_remn, d1_entra,
        d1_slby_exct_amt, d1_buy_exct_amt, d1_out_rep_mor, d1_sel_exct_amt, d1_pymn_alow_amt,
        d2_entra, d2_slby_exct_amt, d2_buy_exct_amt, d2_out_rep_mor, d2_sel_exct_amt,
        d2_pymn_alow_amt, field_50stk_ord_alow_amt => "50stk_ord_alow_amt",
        field_60stk_ord_alow_amt => "60stk_ord_alow_amt",
    } stk_entr_prst {
        crnc_cd, fx_entr, fc_krw_repl_evlta, fc_trst_profa, pymn_alow_amt, pymn_alow_amt_entr,
        ord_alow_amt_entr, fc_uncla, fc_ch_uncla, dly_amt, d1_fx_entr, d2_fx_entr, d3_fx_entr,
        d4_fx_entr,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00001");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt00002_contract() {
    let wire_request = json!({"start_dt": "20261012", "end_dt": "20261013"});
    let request = checked_request!(
        wire_request,
        Kt00002Request {
            start_dt: "20261012".into(),
            end_dt: "20261013".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "daly_prsm_dpst_aset_amt_prst": [
                {
                    "dt": "  +0000.00 ",
                    "entr": "  +0001.00 ",
                    "grnt_use_amt": "  +0002.00 ",
                    "crd_loan": "  +0003.00 ",
                    "ls_grnt": "  +0004.00 ",
                    "repl_amt": "  +0005.00 ",
                    "prsm_dpst_aset_amt": "  +0006.00 ",
                    "prsm_dpst_aset_amt_bncr_skip": "  +0007.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00002(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} daly_prsm_dpst_aset_amt_prst {
        dt, entr, grnt_use_amt, crd_loan, ls_grnt, repl_amt, prsm_dpst_aset_amt,
        prsm_dpst_aset_amt_bncr_skip,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00002");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, start_dt, end_dt);
    reject_fields!(request,
        start_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        end_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_kt00003_contract() {
    let wire_request = json!({"qry_tp": "0"});
    let request = checked_request!(wire_request, Kt00003Request { qry_tp: "0".into() });
    let body: Value = serde_json::from_str(r#"{"prsm_dpst_aset_amt": "  -0000.00 ", "return_code": 0, "unreviewed_marker": "preserved"}"#).unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00003(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { prsm_dpst_aset_amt });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00003");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt00004_contract() {
    let wire_request = json!({"qry_tp": "0", "dmst_stex_tp": "KRX"});
    let request = checked_request!(
        wire_request,
        Kt00004Request {
            qry_tp: "0".into(),
            dmst_stex_tp: "KRX".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "acnt_nm": "  -0000.00 ",
            "brch_nm": "  -0001.00 ",
            "entr": "  -0002.00 ",
            "d2_entra": "  -0003.00 ",
            "tot_est_amt": "  -0004.00 ",
            "aset_evlt_amt": "  -0005.00 ",
            "tot_pur_amt": "  -0006.00 ",
            "prsm_dpst_aset_amt": "  -0007.00 ",
            "tot_grnt_sella": "  -0008.00 ",
            "tdy_lspft_amt": "  -0009.00 ",
            "invt_bsamt": "  -00010.00 ",
            "lspft_amt": "  -00011.00 ",
            "tdy_lspft": "  -00012.00 ",
            "lspft2": "  -00013.00 ",
            "lspft": "  -00014.00 ",
            "tdy_lspft_rt": "  -00015.00 ",
            "lspft_ratio": "  -00016.00 ",
            "lspft_rt": "  -00017.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "stk_acnt_evlt_prst": [
                {
                    "stk_cd": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "rmnd_qty": "  +0002.00 ",
                    "avg_prc": "  +0003.00 ",
                    "cur_prc": "  +0004.00 ",
                    "evlt_amt": "  +0005.00 ",
                    "pl_amt": "  +0006.00 ",
                    "pl_rt": "  +0007.00 ",
                    "loan_dt": "  +0008.00 ",
                    "pur_amt": "  +0009.00 ",
                    "setl_remn": "  +00010.00 ",
                    "pred_buyq": "  +00011.00 ",
                    "pred_sellq": "  +00012.00 ",
                    "tdy_buyq": "  +00013.00 ",
                    "tdy_sellq": "  +00014.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00004(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        acnt_nm, brch_nm, entr, d2_entra, tot_est_amt, aset_evlt_amt, tot_pur_amt,
        prsm_dpst_aset_amt, tot_grnt_sella, tdy_lspft_amt, invt_bsamt, lspft_amt, tdy_lspft,
        lspft2, lspft, tdy_lspft_rt, lspft_ratio, lspft_rt,
    } stk_acnt_evlt_prst {
        stk_cd, stk_nm, rmnd_qty, avg_prc, cur_prc, evlt_amt, pl_amt, pl_rt, loan_dt, pur_amt,
        setl_remn, pred_buyq, pred_sellq, tdy_buyq, tdy_sellq,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00004");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
        dmst_stex_tp: [" ".into(), "X".repeat(7), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt00005_contract() {
    let wire_request = json!({"dmst_stex_tp": "KRX"});
    let request = checked_request!(
        wire_request,
        Kt00005Request {
            dmst_stex_tp: "KRX".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "entr": "  -0000.00 ",
            "entr_d1": "  -0001.00 ",
            "entr_d2": "  -0002.00 ",
            "pymn_alow_amt": "  -0003.00 ",
            "uncl_stk_amt": "  -0004.00 ",
            "repl_amt": "  -0005.00 ",
            "rght_repl_amt": "  -0006.00 ",
            "ord_alowa": "  -0007.00 ",
            "ch_uncla": "  -0008.00 ",
            "crd_int_npay_gold": "  -0009.00 ",
            "etc_loana": "  -00010.00 ",
            "nrpy_loan": "  -00011.00 ",
            "profa_ch": "  -00012.00 ",
            "repl_profa": "  -00013.00 ",
            "stk_buy_tot_amt": "  -00014.00 ",
            "evlt_amt_tot": "  -00015.00 ",
            "tot_pl_tot": "  -00016.00 ",
            "tot_pl_rt": "  -00017.00 ",
            "tot_re_buy_alowa": "  -00018.00 ",
            "20ord_alow_amt": "  -00019.00 ",
            "30ord_alow_amt": "  -00020.00 ",
            "40ord_alow_amt": "  -00021.00 ",
            "50ord_alow_amt": "  -00022.00 ",
            "60ord_alow_amt": "  -00023.00 ",
            "100ord_alow_amt": "  -00024.00 ",
            "crd_loan_tot": "  -00025.00 ",
            "crd_loan_ls_tot": "  -00026.00 ",
            "crd_grnt_rt": "  -00027.00 ",
            "dpst_grnt_use_amt_amt": "  -00028.00 ",
            "grnt_loan_amt": "  -00029.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "stk_cntr_remn": [
                {
                    "crd_tp": "  +0000.00 ",
                    "loan_dt": "  +0001.00 ",
                    "expr_dt": "  +0002.00 ",
                    "stk_cd": "  +0003.00 ",
                    "stk_nm": "  +0004.00 ",
                    "setl_remn": "  +0005.00 ",
                    "cur_qty": "  +0006.00 ",
                    "cur_prc": "  +0007.00 ",
                    "buy_uv": "  +0008.00 ",
                    "pur_amt": "  +0009.00 ",
                    "evlt_amt": "  +00010.00 ",
                    "evltv_prft": "  +00011.00 ",
                    "pl_rt": "  +00012.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00005(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        entr, entr_d1, entr_d2, pymn_alow_amt, uncl_stk_amt, repl_amt, rght_repl_amt,
        ord_alowa, ch_uncla, crd_int_npay_gold, etc_loana, nrpy_loan, profa_ch, repl_profa,
        stk_buy_tot_amt, evlt_amt_tot, tot_pl_tot, tot_pl_rt, tot_re_buy_alowa,
        field_20ord_alow_amt => "20ord_alow_amt", field_30ord_alow_amt => "30ord_alow_amt",
        field_40ord_alow_amt => "40ord_alow_amt", field_50ord_alow_amt => "50ord_alow_amt",
        field_60ord_alow_amt => "60ord_alow_amt", field_100ord_alow_amt => "100ord_alow_amt",
        crd_loan_tot, crd_loan_ls_tot, crd_grnt_rt, dpst_grnt_use_amt_amt, grnt_loan_amt,
    } stk_cntr_remn {
        crd_tp, loan_dt, expr_dt, stk_cd, stk_nm, setl_remn, cur_qty, cur_prc, buy_uv,
        pur_amt, evlt_amt, evltv_prft, pl_rt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00005");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        dmst_stex_tp: [" ".into(), "X".repeat(7), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt00007_contract() {
    let wire_request = json!({
        "ord_dt": "20261012",
        "qry_tp": "1",
        "stk_bond_tp": "0",
        "sell_tp": "2",
        "stk_cd": "005930",
        "fr_ord_no": "0000012",
        "dmst_stex_tp": "%"
    });
    let request = checked_request!(
        wire_request,
        Kt00007Request {
            ord_dt: Some("20261012".into()),
            qry_tp: "1".into(),
            stk_bond_tp: "0".into(),
            sell_tp: "2".into(),
            stk_cd: Some("005930".into()),
            fr_ord_no: Some("0000012".into()),
            dmst_stex_tp: "%".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "acnt_ord_cntr_prps_dtl": [
                {
                    "ord_no": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "trde_tp": "  +0002.00 ",
                    "crd_tp": "  +0003.00 ",
                    "ord_qty": "  +0004.00 ",
                    "ord_uv": "  +0005.00 ",
                    "cnfm_qty": "  +0006.00 ",
                    "acpt_tp": "  +0007.00 ",
                    "rsrv_tp": "  +0008.00 ",
                    "ord_tm": "  +0009.00 ",
                    "ori_ord": "  +00010.00 ",
                    "stk_nm": "  +00011.00 ",
                    "io_tp_nm": "  +00012.00 ",
                    "loan_dt": "  +00013.00 ",
                    "cntr_qty": "  +00014.00 ",
                    "cntr_uv": "  +00015.00 ",
                    "ord_remnq": "  +00016.00 ",
                    "comm_ord_tp": "  +00017.00 ",
                    "mdfy_cncl": "  +00018.00 ",
                    "cnfm_tm": "  +00019.00 ",
                    "dmst_stex_tp": "  +00020.00 ",
                    "cond_uv": "  +00021.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00007(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} acnt_ord_cntr_prps_dtl {
        ord_no, stk_cd, trde_tp, crd_tp, ord_qty, ord_uv, cnfm_qty, acpt_tp, rsrv_tp, ord_tm,
        ori_ord, stk_nm, io_tp_nm, loan_dt, cntr_qty, cntr_uv, ord_remnq, comm_ord_tp,
        mdfy_cncl, cnfm_tm, dmst_stex_tp, cond_uv,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00007");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        ord_dt: [Some("X".repeat(9)), Some("20261399".into())],
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_bond_tp: [" ".into(), "X".repeat(2), "?".into()],
        sell_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_cd: [Some("X".repeat(13))],
        fr_ord_no: [Some("X".repeat(8))],
        dmst_stex_tp: [" ".into(), "X".repeat(7), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt00008_contract() {
    let wire_request = json!({"strt_dcd_seq": "0000001"});
    let request = checked_request!(
        wire_request,
        Kt00008Request {
            strt_dcd_seq: Some("0000001".into())
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "trde_dt": "  -0000.00 ",
            "setl_dt": "  -0001.00 ",
            "sell_amt_sum": "  -0002.00 ",
            "buy_amt_sum": "  -0003.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "acnt_nxdy_setl_frcs_prps_array": [
                {
                    "seq": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "loan_dt": "  +0002.00 ",
                    "qty": "  +0003.00 ",
                    "engg_amt": "  +0004.00 ",
                    "cmsn": "  +0005.00 ",
                    "incm_tax": "  +0006.00 ",
                    "rstx": "  +0007.00 ",
                    "stk_nm": "  +0008.00 ",
                    "sell_tp": "  +0009.00 ",
                    "unp": "  +00010.00 ",
                    "exct_amt": "  +00011.00 ",
                    "trde_tax": "  +00012.00 ",
                    "resi_tax": "  +00013.00 ",
                    "crd_tp": "  +00014.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00008(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        trde_dt, setl_dt, sell_amt_sum, buy_amt_sum,
    } acnt_nxdy_setl_frcs_prps_array {
        seq, stk_cd, loan_dt, qty, engg_amt, cmsn, incm_tax, rstx, stk_nm, sell_tp, unp,
        exct_amt, trde_tax, resi_tax, crd_tp,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00008");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    accept_field!(request, strt_dcd_seq: [None]);
    reject_fields!(request,
        strt_dcd_seq: [Some("".into()), Some("1".into()), Some("000000A".into()), Some("00000001".into()), Some("X".repeat(8))],
    );
}

#[tokio::test]
async fn mock_kt00009_contract() {
    let wire_request = json!({
        "ord_dt": "20261012",
        "stk_bond_tp": "1",
        "mrkt_tp": "3",
        "sell_tp": "2",
        "qry_tp": "0",
        "stk_cd": "005930",
        "fr_ord_no": "0000012",
        "dmst_stex_tp": "%"
    });
    let request = checked_request!(
        wire_request,
        Kt00009Request {
            ord_dt: Some("20261012".into()),
            stk_bond_tp: "1".into(),
            mrkt_tp: "3".into(),
            sell_tp: "2".into(),
            qry_tp: "0".into(),
            stk_cd: Some("005930".into()),
            fr_ord_no: Some("0000012".into()),
            dmst_stex_tp: "%".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "sell_grntl_engg_amt": "  -0000.00 ",
            "buy_engg_amt": "  -0001.00 ",
            "engg_amt": "  -0002.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "acnt_ord_cntr_prst_array": [
                {
                    "stk_bond_tp": "  +0000.00 ",
                    "ord_no": "  +0001.00 ",
                    "stk_cd": "  +0002.00 ",
                    "trde_tp": "  +0003.00 ",
                    "io_tp_nm": "  +0004.00 ",
                    "ord_qty": "  +0005.00 ",
                    "ord_uv": "  +0006.00 ",
                    "cnfm_qty": "  +0007.00 ",
                    "rsrv_oppo": "  +0008.00 ",
                    "cntr_no": "  +0009.00 ",
                    "acpt_tp": "  +00010.00 ",
                    "orig_ord_no": "  +00011.00 ",
                    "stk_nm": "  +00012.00 ",
                    "setl_tp": "  +00013.00 ",
                    "crd_deal_tp": "  +00014.00 ",
                    "cntr_qty": "  +00015.00 ",
                    "cntr_uv": "  +00016.00 ",
                    "comm_ord_tp": "  +00017.00 ",
                    "mdfy_cncl_tp": "  +00018.00 ",
                    "cntr_tm": "  +00019.00 ",
                    "dmst_stex_tp": "  +00020.00 ",
                    "cond_uv": "  +00021.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00009(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        sell_grntl_engg_amt, buy_engg_amt, engg_amt,
    } acnt_ord_cntr_prst_array {
        stk_bond_tp, ord_no, stk_cd, trde_tp, io_tp_nm, ord_qty, ord_uv, cnfm_qty, rsrv_oppo,
        cntr_no, acpt_tp, orig_ord_no, stk_nm, setl_tp, crd_deal_tp, cntr_qty, cntr_uv,
        comm_ord_tp, mdfy_cncl_tp, cntr_tm, dmst_stex_tp, cond_uv,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00009");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        ord_dt: [Some("X".repeat(9)), Some("20261399".into())],
        stk_bond_tp: [" ".into(), "X".repeat(2), "?".into()],
        mrkt_tp: [" ".into(), "X".repeat(2), "?".into()],
        sell_tp: [" ".into(), "X".repeat(2), "?".into()],
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_cd: [Some("X".repeat(13))],
        fr_ord_no: [Some("X".repeat(8))],
        dmst_stex_tp: [" ".into(), "X".repeat(7), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt00010_contract() {
    let wire_request = json!({
        "io_amt": "40000",
        "stk_cd": "005930",
        "trde_tp": "1",
        "trde_qty": "3",
        "uv": "12500",
        "exp_buy_unp": "12600"
    });
    let request = checked_request!(
        wire_request,
        Kt00010Request {
            io_amt: Some("40000".into()),
            stk_cd: "005930".into(),
            trde_tp: "1".into(),
            trde_qty: Some("3".into()),
            uv: "12500".into(),
            exp_buy_unp: Some("12600".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "profa_20ord_alow_amt": "  -0000.00 ",
            "profa_20ord_alowq": "  -0001.00 ",
            "profa_30ord_alow_amt": "  -0002.00 ",
            "profa_30ord_alowq": "  -0003.00 ",
            "profa_40ord_alow_amt": "  -0004.00 ",
            "profa_40ord_alowq": "  -0005.00 ",
            "profa_50ord_alow_amt": "  -0006.00 ",
            "profa_50ord_alowq": "  -0007.00 ",
            "profa_60ord_alow_amt": "  -0008.00 ",
            "profa_60ord_alowq": "  -0009.00 ",
            "profa_rdex_60ord_alow_amt": "  -00010.00 ",
            "profa_rdex_60ord_alowq": "  -00011.00 ",
            "profa_100ord_alow_amt": "  -00012.00 ",
            "profa_100ord_alowq": "  -00013.00 ",
            "pred_reu_alowa": "  -00014.00 ",
            "tdy_reu_alowa": "  -00015.00 ",
            "entr": "  -00016.00 ",
            "repl_amt": "  -00017.00 ",
            "uncla": "  -00018.00 ",
            "ord_pos_repl": "  -00019.00 ",
            "ord_alowa": "  -00020.00 ",
            "wthd_alowa": "  -00021.00 ",
            "nxdy_wthd_alowa": "  -00022.00 ",
            "pur_amt": "  -00023.00 ",
            "cmsn": "  -00024.00 ",
            "pur_exct_amt": "  -00025.00 ",
            "d2entra": "  -00026.00 ",
            "profa_rdex_aplc_tp": "  -00027.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00010(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        profa_20ord_alow_amt, profa_20ord_alowq, profa_30ord_alow_amt, profa_30ord_alowq,
        profa_40ord_alow_amt, profa_40ord_alowq, profa_50ord_alow_amt, profa_50ord_alowq,
        profa_60ord_alow_amt, profa_60ord_alowq, profa_rdex_60ord_alow_amt,
        profa_rdex_60ord_alowq, profa_100ord_alow_amt, profa_100ord_alowq, pred_reu_alowa,
        tdy_reu_alowa, entr, repl_amt, uncla, ord_pos_repl, ord_alowa, wthd_alowa,
        nxdy_wthd_alowa, pur_amt, cmsn, pur_exct_amt, d2entra, profa_rdex_aplc_tp,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00010");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        io_amt: [Some("X".repeat(13))],
        stk_cd: [" ".into(), "X".repeat(13)],
        trde_tp: [" ".into(), "X".repeat(2), "?".into()],
        trde_qty: [Some("X".repeat(11))],
        uv: [" ".into(), "X".repeat(11)],
        exp_buy_unp: [Some("X".repeat(11))],
    );
}

#[tokio::test]
async fn mock_kt00011_contract() {
    let wire_request = json!({"stk_cd": "005930", "uv": "1"});
    let request = checked_request!(
        wire_request,
        Kt00011Request {
            stk_cd: "005930".into(),
            uv: Some("1".into())
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "stk_profa_rt": "  -0000.00 ",
            "profa_rt": "  -0001.00 ",
            "aplc_rt": "  -0002.00 ",
            "profa_20ord_alow_amt": "  -0003.00 ",
            "profa_20ord_alowq": "  -0004.00 ",
            "profa_20pred_reu_amt": "  -0005.00 ",
            "profa_20tdy_reu_amt": "  -0006.00 ",
            "profa_30ord_alow_amt": "  -0007.00 ",
            "profa_30ord_alowq": "  -0008.00 ",
            "profa_30pred_reu_amt": "  -0009.00 ",
            "profa_30tdy_reu_amt": "  -00010.00 ",
            "profa_40ord_alow_amt": "  -00011.00 ",
            "profa_40ord_alowq": "  -00012.00 ",
            "profa_40pred_reu_amt": "  -00013.00 ",
            "profa_40tdy_reu_amt": "  -00014.00 ",
            "profa_50ord_alow_amt": "  -00015.00 ",
            "profa_50ord_alowq": "  -00016.00 ",
            "profa_50pred_reu_amt": "  -00017.00 ",
            "profa_50tdy_reu_amt": "  -00018.00 ",
            "profa_60ord_alow_amt": "  -00019.00 ",
            "profa_60ord_alowq": "  -00020.00 ",
            "profa_60pred_reu_amt": "  -00021.00 ",
            "profa_60tdy_reu_amt": "  -00022.00 ",
            "profa_100ord_alow_amt": "  -00023.00 ",
            "profa_100ord_alowq": "  -00024.00 ",
            "profa_100pred_reu_amt": "  -00025.00 ",
            "profa_100tdy_reu_amt": "  -00026.00 ",
            "min_ord_alow_amt": "  -00027.00 ",
            "min_ord_alowq": "  -00028.00 ",
            "min_pred_reu_amt": "  -00029.00 ",
            "min_tdy_reu_amt": "  -00030.00 ",
            "entr": "  -00031.00 ",
            "repl_amt": "  -00032.00 ",
            "uncla": "  -00033.00 ",
            "ord_pos_repl": "  -00034.00 ",
            "ord_alowa": "  -00035.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00011(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        stk_profa_rt, profa_rt, aplc_rt, profa_20ord_alow_amt, profa_20ord_alowq,
        profa_20pred_reu_amt, profa_20tdy_reu_amt, profa_30ord_alow_amt, profa_30ord_alowq,
        profa_30pred_reu_amt, profa_30tdy_reu_amt, profa_40ord_alow_amt, profa_40ord_alowq,
        profa_40pred_reu_amt, profa_40tdy_reu_amt, profa_50ord_alow_amt, profa_50ord_alowq,
        profa_50pred_reu_amt, profa_50tdy_reu_amt, profa_60ord_alow_amt, profa_60ord_alowq,
        profa_60pred_reu_amt, profa_60tdy_reu_amt, profa_100ord_alow_amt, profa_100ord_alowq,
        profa_100pred_reu_amt, profa_100tdy_reu_amt, min_ord_alow_amt, min_ord_alowq,
        min_pred_reu_amt, min_tdy_reu_amt, entr, repl_amt, uncla, ord_pos_repl, ord_alowa,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00011");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        stk_cd: [" ".into(), "X".repeat(13)],
        uv: [Some("X".repeat(11))],
    );
}

#[tokio::test]
async fn mock_kt00012_contract() {
    let wire_request = json!({"stk_cd": "005930", "uv": "1"});
    let request = checked_request!(
        wire_request,
        Kt00012Request {
            stk_cd: "005930".into(),
            uv: Some("1".into())
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "stk_assr_rt": "  -0000.00 ",
            "stk_assr_rt_nm": "  -0001.00 ",
            "assr_30ord_alow_amt": "  -0002.00 ",
            "assr_30ord_alowq": "  -0003.00 ",
            "assr_30pred_reu_amt": "  -0004.00 ",
            "assr_30tdy_reu_amt": "  -0005.00 ",
            "assr_40ord_alow_amt": "  -0006.00 ",
            "assr_40ord_alowq": "  -0007.00 ",
            "assr_40pred_reu_amt": "  -0008.00 ",
            "assr_40tdy_reu_amt": "  -0009.00 ",
            "assr_50ord_alow_amt": "  -00010.00 ",
            "assr_50ord_alowq": "  -00011.00 ",
            "assr_50pred_reu_amt": "  -00012.00 ",
            "assr_50tdy_reu_amt": "  -00013.00 ",
            "assr_60ord_alow_amt": "  -00014.00 ",
            "assr_60ord_alowq": "  -00015.00 ",
            "assr_60pred_reu_amt": "  -00016.00 ",
            "assr_60tdy_reu_amt": "  -00017.00 ",
            "entr": "  -00018.00 ",
            "repl_amt": "  -00019.00 ",
            "uncla": "  -00020.00 ",
            "ord_pos_repl": "  -00021.00 ",
            "ord_alowa": "  -00022.00 ",
            "out_alowa": "  -00023.00 ",
            "out_pos_qty": "  -00024.00 ",
            "min_amt": "  -00025.00 ",
            "min_qty": "  -00026.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00012(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        stk_assr_rt, stk_assr_rt_nm, assr_30ord_alow_amt, assr_30ord_alowq,
        assr_30pred_reu_amt, assr_30tdy_reu_amt, assr_40ord_alow_amt, assr_40ord_alowq,
        assr_40pred_reu_amt, assr_40tdy_reu_amt, assr_50ord_alow_amt, assr_50ord_alowq,
        assr_50pred_reu_amt, assr_50tdy_reu_amt, assr_60ord_alow_amt, assr_60ord_alowq,
        assr_60pred_reu_amt, assr_60tdy_reu_amt, entr, repl_amt, uncla, ord_pos_repl,
        ord_alowa, out_alowa, out_pos_qty, min_amt, min_qty,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00012");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        stk_cd: [" ".into(), "X".repeat(13)],
        uv: [Some("X".repeat(11))],
    );
}

#[tokio::test]
async fn mock_kt00013_contract() {
    let wire_request = json!({});
    let request: Kt00013Request = serde_json::from_value(wire_request.clone()).unwrap();
    let body: Value = serde_json::from_str(
        r#"{
            "tdy_reu_objt_amt": "  -0000.00 ",
            "tdy_reu_use_amt": "  -0001.00 ",
            "tdy_reu_alowa": "  -0002.00 ",
            "tdy_reu_lmtt_amt": "  -0003.00 ",
            "tdy_reu_alowa_fin": "  -0004.00 ",
            "pred_reu_objt_amt": "  -0005.00 ",
            "pred_reu_use_amt": "  -0006.00 ",
            "pred_reu_alowa": "  -0007.00 ",
            "pred_reu_lmtt_amt": "  -0008.00 ",
            "pred_reu_alowa_fin": "  -0009.00 ",
            "ch_amt": "  -00010.00 ",
            "ch_profa": "  -00011.00 ",
            "use_pos_ch": "  -00012.00 ",
            "ch_use_lmtt_amt": "  -00013.00 ",
            "use_pos_ch_fin": "  -00014.00 ",
            "repl_amt_amt": "  -00015.00 ",
            "repl_profa": "  -00016.00 ",
            "use_pos_repl": "  -00017.00 ",
            "repl_use_lmtt_amt": "  -00018.00 ",
            "use_pos_repl_fin": "  -00019.00 ",
            "crd_grnta_ch": "  -00020.00 ",
            "crd_grnta_repl": "  -00021.00 ",
            "crd_grnt_ch": "  -00022.00 ",
            "crd_grnt_repl": "  -00023.00 ",
            "uncla": "  -00024.00 ",
            "ls_grnt_reu_gold": "  -00025.00 ",
            "20ord_alow_amt": "  -00026.00 ",
            "30ord_alow_amt": "  -00027.00 ",
            "40ord_alow_amt": "  -00028.00 ",
            "50ord_alow_amt": "  -00029.00 ",
            "60ord_alow_amt": "  -00030.00 ",
            "100ord_alow_amt": "  -00031.00 ",
            "tdy_crd_rpya_loss_amt": "  -00032.00 ",
            "pred_crd_rpya_loss_amt": "  -00033.00 ",
            "tdy_ls_rpya_loss_repl_profa": "  -00034.00 ",
            "pred_ls_rpya_loss_repl_profa": "  -00035.00 ",
            "evlt_repl_amt_spg_use_skip": "  -00036.00 ",
            "evlt_repl_rt": "  -00037.00 ",
            "crd_repl_profa": "  -00038.00 ",
            "ch_ord_repl_profa": "  -00039.00 ",
            "crd_ord_repl_profa": "  -00040.00 ",
            "crd_repl_conv_gold": "  -00041.00 ",
            "repl_alowa": "  -00042.00 ",
            "repl_alowa_2": "  -00043.00 ",
            "ch_repl_lck_gold": "  -00044.00 ",
            "crd_repl_lck_gold": "  -00045.00 ",
            "ch_ord_alow_repla": "  -00046.00 ",
            "crd_ord_alow_repla": "  -00047.00 ",
            "d2vexct_entr": "  -00048.00 ",
            "d2ch_ord_alow_amt": "  -00049.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00013(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tdy_reu_objt_amt, tdy_reu_use_amt, tdy_reu_alowa, tdy_reu_lmtt_amt, tdy_reu_alowa_fin,
        pred_reu_objt_amt, pred_reu_use_amt, pred_reu_alowa, pred_reu_lmtt_amt,
        pred_reu_alowa_fin, ch_amt, ch_profa, use_pos_ch, ch_use_lmtt_amt, use_pos_ch_fin,
        repl_amt_amt, repl_profa, use_pos_repl, repl_use_lmtt_amt, use_pos_repl_fin,
        crd_grnta_ch, crd_grnta_repl, crd_grnt_ch, crd_grnt_repl, uncla, ls_grnt_reu_gold,
        field_20ord_alow_amt => "20ord_alow_amt", field_30ord_alow_amt => "30ord_alow_amt",
        field_40ord_alow_amt => "40ord_alow_amt", field_50ord_alow_amt => "50ord_alow_amt",
        field_60ord_alow_amt => "60ord_alow_amt", field_100ord_alow_amt => "100ord_alow_amt",
        tdy_crd_rpya_loss_amt, pred_crd_rpya_loss_amt, tdy_ls_rpya_loss_repl_profa,
        pred_ls_rpya_loss_repl_profa, evlt_repl_amt_spg_use_skip, evlt_repl_rt,
        crd_repl_profa, ch_ord_repl_profa, crd_ord_repl_profa, crd_repl_conv_gold, repl_alowa,
        repl_alowa_2, ch_repl_lck_gold, crd_repl_lck_gold, ch_ord_alow_repla,
        crd_ord_alow_repla, d2vexct_entr, d2ch_ord_alow_amt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00013");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);
}

#[tokio::test]
async fn mock_kt00016_contract() {
    let wire_request = json!({"fr_dt": "20261012", "to_dt": "20261013"});
    let request = checked_request!(
        wire_request,
        Kt00016Request {
            fr_dt: "20261012".into(),
            to_dt: "20261013".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "mang_empno": "  -0000.00 ",
            "mngr_nm": "  -0001.00 ",
            "dept_nm": "  -0002.00 ",
            "entr_fr": "  -0003.00 ",
            "entr_to": "  -0004.00 ",
            "scrt_evlt_amt_fr": "  -0005.00 ",
            "scrt_evlt_amt_to": "  -0006.00 ",
            "ls_grnt_fr": "  -0007.00 ",
            "ls_grnt_to": "  -0008.00 ",
            "crd_loan_fr": "  -0009.00 ",
            "crd_loan_to": "  -00010.00 ",
            "ch_uncla_fr": "  -00011.00 ",
            "ch_uncla_to": "  -00012.00 ",
            "krw_asgna_fr": "  -00013.00 ",
            "krw_asgna_to": "  -00014.00 ",
            "ls_evlta_fr": "  -00015.00 ",
            "ls_evlta_to": "  -00016.00 ",
            "rght_evlta_fr": "  -00017.00 ",
            "rght_evlta_to": "  -00018.00 ",
            "loan_amt_fr": "  -00019.00 ",
            "loan_amt_to": "  -00020.00 ",
            "etc_loana_fr": "  -00021.00 ",
            "etc_loana_to": "  -00022.00 ",
            "crd_int_npay_gold_fr": "  -00023.00 ",
            "crd_int_npay_gold_to": "  -00024.00 ",
            "crd_int_fr": "  -00025.00 ",
            "crd_int_to": "  -00026.00 ",
            "tot_amt_fr": "  -00027.00 ",
            "tot_amt_to": "  -00028.00 ",
            "invt_bsamt": "  -00029.00 ",
            "evltv_prft": "  -00030.00 ",
            "prft_rt": "  -00031.00 ",
            "tern_rt": "  -00032.00 ",
            "termin_tot_trns": "  -00033.00 ",
            "termin_tot_pymn": "  -00034.00 ",
            "termin_tot_inq": "  -00035.00 ",
            "termin_tot_outq": "  -00036.00 ",
            "futr_repl_sella": "  -00037.00 ",
            "trst_repl_sella": "  -00038.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00016(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        mang_empno, mngr_nm, dept_nm, entr_fr, entr_to, scrt_evlt_amt_fr, scrt_evlt_amt_to,
        ls_grnt_fr, ls_grnt_to, crd_loan_fr, crd_loan_to, ch_uncla_fr, ch_uncla_to,
        krw_asgna_fr, krw_asgna_to, ls_evlta_fr, ls_evlta_to, rght_evlta_fr, rght_evlta_to,
        loan_amt_fr, loan_amt_to, etc_loana_fr, etc_loana_to, crd_int_npay_gold_fr,
        crd_int_npay_gold_to, crd_int_fr, crd_int_to, tot_amt_fr, tot_amt_to, invt_bsamt,
        evltv_prft, prft_rt, tern_rt, termin_tot_trns, termin_tot_pymn, termin_tot_inq,
        termin_tot_outq, futr_repl_sella, trst_repl_sella,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00016");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, fr_dt, to_dt);
    reject_fields!(request,
        fr_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        to_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_kt00017_contract() {
    let wire_request = json!({});
    let request: Kt00017Request = serde_json::from_value(wire_request.clone()).unwrap();
    let body: Value = serde_json::from_str(
        r#"{
            "d2_entra": "  -0000.00 ",
            "crd_int_npay_gold": "  -0001.00 ",
            "etc_loana": "  -0002.00 ",
            "gnrl_stk_evlt_amt_d2": "  -0003.00 ",
            "dpst_grnt_use_amt_d2": "  -0004.00 ",
            "crd_stk_evlt_amt_d2": "  -0005.00 ",
            "crd_loan_d2": "  -0006.00 ",
            "crd_loan_evlta_d2": "  -0007.00 ",
            "crd_ls_grnt_d2": "  -0008.00 ",
            "crd_ls_evlta_d2": "  -0009.00 ",
            "ina_amt": "  -00010.00 ",
            "outa": "  -00011.00 ",
            "inq_amt": "  -00012.00 ",
            "outq_amt": "  -00013.00 ",
            "sell_amt": "  -00014.00 ",
            "buy_amt": "  -00015.00 ",
            "cmsn": "  -00016.00 ",
            "tax": "  -00017.00 ",
            "stk_pur_cptal_loan_amt": "  -00018.00 ",
            "rp_evlt_amt": "  -00019.00 ",
            "bd_evlt_amt": "  -00020.00 ",
            "elsevlt_amt": "  -00021.00 ",
            "crd_int_amt": "  -00022.00 ",
            "sel_prica_grnt_loan_int_amt_amt": "  -00023.00 ",
            "dvida_amt": "  -00024.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00017(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        d2_entra, crd_int_npay_gold, etc_loana, gnrl_stk_evlt_amt_d2, dpst_grnt_use_amt_d2,
        crd_stk_evlt_amt_d2, crd_loan_d2, crd_loan_evlta_d2, crd_ls_grnt_d2, crd_ls_evlta_d2,
        ina_amt, outa, inq_amt, outq_amt, sell_amt, buy_amt, cmsn, tax,
        stk_pur_cptal_loan_amt, rp_evlt_amt, bd_evlt_amt, elsevlt_amt, crd_int_amt,
        sel_prica_grnt_loan_int_amt_amt, dvida_amt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00017");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);
}

#[tokio::test]
async fn mock_kt00018_contract() {
    let wire_request = json!({"qry_tp": "1", "dmst_stex_tp": "KRX"});
    let request = checked_request!(
        wire_request,
        Kt00018Request {
            qry_tp: "1".into(),
            dmst_stex_tp: "KRX".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_pur_amt": "  -0000.00 ",
            "tot_evlt_amt": "  -0001.00 ",
            "tot_evlt_pl": "  -0002.00 ",
            "tot_prft_rt": "  -0003.00 ",
            "prsm_dpst_aset_amt": "  -0004.00 ",
            "tot_loan_amt": "  -0005.00 ",
            "tot_crd_loan_amt": "  -0006.00 ",
            "tot_crd_ls_amt": "  -0007.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "acnt_evlt_remn_indv_tot": [
                {
                    "stk_cd": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "evltv_prft": "  +0002.00 ",
                    "prft_rt": "  +0003.00 ",
                    "pur_pric": "  +0004.00 ",
                    "pred_close_pric": "  +0005.00 ",
                    "rmnd_qty": "  +0006.00 ",
                    "trde_able_qty": "  +0007.00 ",
                    "cur_prc": "  +0008.00 ",
                    "pred_buyq": "  +0009.00 ",
                    "pred_sellq": "  +00010.00 ",
                    "tdy_buyq": "  +00011.00 ",
                    "tdy_sellq": "  +00012.00 ",
                    "pur_amt": "  +00013.00 ",
                    "pur_cmsn": "  +00014.00 ",
                    "evlt_amt": "  +00015.00 ",
                    "sell_cmsn": "  +00016.00 ",
                    "tax": "  +00017.00 ",
                    "sum_cmsn": "  +00018.00 ",
                    "poss_rt": "  +00019.00 ",
                    "crd_tp": "  +00020.00 ",
                    "crd_tp_nm": "  +00021.00 ",
                    "crd_loan_dt": "  +00022.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt00018(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tot_pur_amt, tot_evlt_amt, tot_evlt_pl, tot_prft_rt, prsm_dpst_aset_amt, tot_loan_amt,
        tot_crd_loan_amt, tot_crd_ls_amt,
    } acnt_evlt_remn_indv_tot {
        stk_cd, stk_nm, evltv_prft, prft_rt, pur_pric, pred_close_pric, rmnd_qty,
        trde_able_qty, cur_prc, pred_buyq, pred_sellq, tdy_buyq, tdy_sellq, pur_amt, pur_cmsn,
        evlt_amt, sell_cmsn, tax, sum_cmsn, poss_rt, crd_tp, crd_tp_nm, crd_loan_dt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt00018");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
        dmst_stex_tp: [" ".into(), "X".repeat(7), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt50020_contract() {
    let wire_request = json!({});
    let request: Kt50020Request = serde_json::from_value(wire_request.clone()).unwrap();
    let body: Value = serde_json::from_str(
        r#"{
            "tot_entr": "  -0000.00 ",
            "net_entr": "  -0001.00 ",
            "tot_est_amt": "  -0002.00 ",
            "net_amt": "  -0003.00 ",
            "tot_book_amt2": "  -0004.00 ",
            "tot_dep_amt": "  -0005.00 ",
            "paym_alowa": "  -0006.00 ",
            "pl_amt": "  -0007.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "gold_acnt_evlt_prst": [
                {
                    "stk_cd": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "real_qty": "  +0002.00 ",
                    "avg_prc": "  +0003.00 ",
                    "cur_prc": "  +0004.00 ",
                    "est_amt": "  +0005.00 ",
                    "est_lspft": "  +0006.00 ",
                    "est_ratio": "  +0007.00 ",
                    "cmsn": "  +0008.00 ",
                    "vlad_tax": "  +0009.00 ",
                    "book_amt2": "  +00010.00 ",
                    "pl_prch_prc": "  +00011.00 ",
                    "qty": "  +00012.00 ",
                    "buy_qty": "  +00013.00 ",
                    "sell_qty": "  +00014.00 ",
                    "able_qty": "  +00015.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt50020(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tot_entr, net_entr, tot_est_amt, net_amt, tot_book_amt2, tot_dep_amt, paym_alowa,
        pl_amt,
    } gold_acnt_evlt_prst {
        stk_cd, stk_nm, real_qty, avg_prc, cur_prc, est_amt, est_lspft, est_ratio, cmsn,
        vlad_tax, book_amt2, pl_prch_prc, qty, buy_qty, sell_qty, able_qty,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt50020");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);
}

#[tokio::test]
async fn mock_kt50021_contract() {
    let wire_request = json!({});
    let request: Kt50021Request = serde_json::from_value(wire_request.clone()).unwrap();
    let body: Value = serde_json::from_str(
        r#"{
            "entra": "  -0000.00 ",
            "profa_ch": "  -0001.00 ",
            "chck_ina_amt": "  -0002.00 ",
            "etc_loan": "  -0003.00 ",
            "etc_loan_dlfe": "  -0004.00 ",
            "etc_loan_tot": "  -0005.00 ",
            "prsm_entra": "  -0006.00 ",
            "buy_exct_amt": "  -0007.00 ",
            "sell_exct_amt": "  -0008.00 ",
            "sell_buy_exct_amt": "  -0009.00 ",
            "dly_amt": "  -00010.00 ",
            "prsm_pymn_alow_amt": "  -00011.00 ",
            "pymn_alow_amt": "  -00012.00 ",
            "ord_alow_amt": "  -00013.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt50021(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        entra, profa_ch, chck_ina_amt, etc_loan, etc_loan_dlfe, etc_loan_tot, prsm_entra,
        buy_exct_amt, sell_exct_amt, sell_buy_exct_amt, dly_amt, prsm_pymn_alow_amt,
        pymn_alow_amt, ord_alow_amt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt50021");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);
}

#[tokio::test]
async fn mock_kt50030_contract() {
    let wire_request = json!({
        "ord_dt": "20261012",
        "qry_tp": "1",
        "mrkt_deal_tp": "5",
        "stk_bond_tp": "0",
        "slby_tp": "2",
        "stk_cd": "M04020000",
        "fr_ord_no": "0000012",
        "dmst_stex_tp": "KRX"
    });
    let request = checked_request!(
        wire_request,
        Kt50030Request {
            ord_dt: "20261012".into(),
            qry_tp: Some("1".into()),
            mrkt_deal_tp: "5".into(),
            stk_bond_tp: "0".into(),
            slby_tp: "2".into(),
            stk_cd: Some("M04020000".into()),
            fr_ord_no: Some("0000012".into()),
            dmst_stex_tp: Some("KRX".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "acnt_ord_cntr_prst": [
                {
                    "stk_bond_tp": "  +0000.00 ",
                    "ord_no": "  +0001.00 ",
                    "stk_cd": "  +0002.00 ",
                    "trde_tp": "  +0003.00 ",
                    "io_tp_nm": "  +0004.00 ",
                    "ord_qty": "  +0005.00 ",
                    "ord_uv": "  +0006.00 ",
                    "cnfm_qty": "  +0007.00 ",
                    "data_send_end_tp": "  +0008.00 ",
                    "mrkt_deal_tp": "  +0009.00 ",
                    "rsrv_tp": "  +00010.00 ",
                    "orig_ord_no": "  +00011.00 ",
                    "stk_nm": "  +00012.00 ",
                    "dcd_tp_nm": "  +00013.00 ",
                    "crd_deal_tp": "  +00014.00 ",
                    "cntr_qty": "  +00015.00 ",
                    "cntr_uv": "  +00016.00 ",
                    "ord_remnq": "  +00017.00 ",
                    "comm_ord_tp": "  +00018.00 ",
                    "mdfy_cncl_tp": "  +00019.00 ",
                    "dmst_stex_tp": "  +00020.00 ",
                    "cond_uv": "  +00021.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt50030(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} acnt_ord_cntr_prst {
        stk_bond_tp, ord_no, stk_cd, trde_tp, io_tp_nm, ord_qty, ord_uv, cnfm_qty,
        data_send_end_tp, mrkt_deal_tp, rsrv_tp, orig_ord_no, stk_nm, dcd_tp_nm, crd_deal_tp,
        cntr_qty, cntr_uv, ord_remnq, comm_ord_tp, mdfy_cncl_tp, dmst_stex_tp, cond_uv,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt50030");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    let mut omitted = request.clone();
    omitted.dmst_stex_tp = None;
    assert!(omitted.validate().is_ok());
    assert!(
        serde_json::to_value(omitted)
            .unwrap()
            .get("dmst_stex_tp")
            .is_none()
    );

    accept_field!(request, stk_cd: [None, Some("".into()), Some("M04020000".into()), Some("M04020100".into())]);
    reject_fields!(request,
        ord_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        qry_tp: [Some("X".repeat(2)), Some("?".into())],
        mrkt_deal_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_bond_tp: [" ".into(), "X".repeat(2), "?".into()],
        slby_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_cd: [Some(" ".into()), Some("M04020200".into()), Some("X".repeat(13))],
        fr_ord_no: [Some("X".repeat(8))],
        dmst_stex_tp: [
            Some("X".repeat(7)), Some("?".into()), Some("%".into()),
            Some("NXT".into()), Some("SOR".into()), Some("".into()),
        ],
    );
}

#[tokio::test]
async fn mock_kt50031_contract() {
    let wire_request = json!({
        "ord_dt": "20261012",
        "qry_tp": "1",
        "stk_bond_tp": "0",
        "sell_tp": "2",
        "stk_cd": "M04020100",
        "fr_ord_no": "0000012",
        "dmst_stex_tp": "%"
    });
    let request = checked_request!(
        wire_request,
        Kt50031Request {
            ord_dt: Some("20261012".into()),
            qry_tp: "1".into(),
            stk_bond_tp: "0".into(),
            sell_tp: "2".into(),
            stk_cd: Some("M04020100".into()),
            fr_ord_no: Some("0000012".into()),
            dmst_stex_tp: "%".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "acnt_ord_cntr_prps_dtl": [
                {
                    "ord_no": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "trde_tp": "  +0002.00 ",
                    "crd_tp": "  +0003.00 ",
                    "ord_qty": "  +0004.00 ",
                    "ord_uv": "  +0005.00 ",
                    "cnfm_qty": "  +0006.00 ",
                    "acpt_tp": "  +0007.00 ",
                    "rsrv_tp": "  +0008.00 ",
                    "ord_tm": "  +0009.00 ",
                    "ori_ord": "  +00010.00 ",
                    "stk_nm": "  +00011.00 ",
                    "io_tp_nm": "  +00012.00 ",
                    "loan_dt": "  +00013.00 ",
                    "cntr_qty": "  +00014.00 ",
                    "cntr_uv": "  +00015.00 ",
                    "ord_remnq": "  +00016.00 ",
                    "comm_ord_tp": "  +00017.00 ",
                    "mdfy_cncl": "  +00018.00 ",
                    "cnfm_tm": "  +00019.00 ",
                    "dmst_stex_tp": "  +00020.00 ",
                    "cond_uv": "  +00021.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt50031(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} acnt_ord_cntr_prps_dtl {
        ord_no, stk_cd, trde_tp, crd_tp, ord_qty, ord_uv, cnfm_qty, acpt_tp, rsrv_tp, ord_tm,
        ori_ord, stk_nm, io_tp_nm, loan_dt, cntr_qty, cntr_uv, ord_remnq, comm_ord_tp,
        mdfy_cncl, cnfm_tm, dmst_stex_tp, cond_uv,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt50031");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    for exchange in ["%", "KRX", "NXT", "SOR"] {
        let mut query = request.clone();
        query.dmst_stex_tp = exchange.into();
        assert!(query.validate().is_ok(), "{exchange}");
    }

    accept_field!(request, stk_cd: [None, Some("".into()), Some("M04020000".into()), Some("M04020100".into())]);
    reject_fields!(request,
        ord_dt: [Some("X".repeat(9)), Some("20261399".into())],
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_bond_tp: [" ".into(), "X".repeat(2), "?".into()],
        sell_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_cd: [Some(" ".into()), Some("M04020200".into()), Some("X".repeat(13))],
        fr_ord_no: [Some("X".repeat(8))],
        dmst_stex_tp: [" ".into(), "X".repeat(7), "?".into()],
    );
}

#[tokio::test]
async fn mock_kt50032_contract() {
    let wire_request =
        json!({"strt_dt": "20261012", "end_dt": "20261013", "tp": "0", "stk_cd": "M04020000"});
    let request = checked_request!(
        wire_request,
        Kt50032Request {
            strt_dt: Some("20261012".into()),
            end_dt: Some("20261013".into()),
            tp: Some("0".into()),
            stk_cd: Some("M04020000".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "acnt_print": "  -0000.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "gold_trde_hist": [
                {
                    "deal_dt": "  +0000.00 ",
                    "deal_no": "  +0001.00 ",
                    "rmrk_nm": "  +0002.00 ",
                    "deal_qty": "  +0003.00 ",
                    "gold_spot_vat": "  +0004.00 ",
                    "exct_amt": "  +0005.00 ",
                    "dly_sum": "  +0006.00 ",
                    "entra_remn": "  +0007.00 ",
                    "mdia_nm": "  +0008.00 ",
                    "orig_deal_no": "  +0009.00 ",
                    "stk_nm": "  +00010.00 ",
                    "uv_exrt": "  +00011.00 ",
                    "cmsn": "  +00012.00 ",
                    "uncl_ocr": "  +00013.00 ",
                    "rpym_sum": "  +00014.00 ",
                    "spot_remn": "  +00015.00 ",
                    "proc_time": "  +00016.00 ",
                    "rcpy_no": "  +00017.00 ",
                    "stk_cd": "  +00018.00 ",
                    "deal_amt": "  +00019.00 ",
                    "tax_tot_amt": "  +00020.00 ",
                    "cntr_dt": "  +00021.00 ",
                    "proc_brch_nm": "  +00022.00 ",
                    "prcsr": "  +00023.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt50032(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { acnt_print } gold_trde_hist {
        deal_dt, deal_no, rmrk_nm, deal_qty, gold_spot_vat, exct_amt, dly_sum, entra_remn,
        mdia_nm, orig_deal_no, stk_nm, uv_exrt, cmsn, uncl_ocr, rpym_sum, spot_remn,
        proc_time, rcpy_no, stk_cd, deal_amt, tax_tot_amt, cntr_dt, proc_brch_nm, prcsr,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt50032");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, strt_dt, end_dt);
    accept_field!(request, stk_cd: [None, Some("".into()), Some("M04020000".into()), Some("M04020100".into())]);
    reject_fields!(request,
        strt_dt: [Some("X".repeat(9)), Some("20261399".into())],
        end_dt: [Some("X".repeat(9)), Some("20261399".into())],
        tp: [Some("X".repeat(2)), Some("?".into())],
        stk_cd: [Some(" ".into()), Some("M04020200".into()), Some("X".repeat(13))],
    );
}

#[tokio::test]
async fn mock_kt50075_contract() {
    let wire_request = json!({
        "ord_dt": "20261012",
        "qry_tp": "1",
        "mrkt_deal_tp": "5",
        "stk_bond_tp": "0",
        "sell_tp": "2",
        "stk_cd": "M04020100",
        "fr_ord_no": "0000012",
        "dmst_stex_tp": "KRX"
    });
    let request = checked_request!(
        wire_request,
        Kt50075Request {
            ord_dt: "20261012".into(),
            qry_tp: Some("1".into()),
            mrkt_deal_tp: "5".into(),
            stk_bond_tp: "0".into(),
            sell_tp: "2".into(),
            stk_cd: Some("M04020100".into()),
            fr_ord_no: Some("0000012".into()),
            dmst_stex_tp: Some("KRX".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "acnt_ord_oso_prst": [
                {
                    "stk_bond_tp": "  +0000.00 ",
                    "ord_no": "  +0001.00 ",
                    "stk_cd": "  +0002.00 ",
                    "trde_tp": "  +0003.00 ",
                    "io_tp_nm": "  +0004.00 ",
                    "ord_qty": "  +0005.00 ",
                    "ord_uv": "  +0006.00 ",
                    "cnfm_qty": "  +0007.00 ",
                    "data_send_end_tp": "  +0008.00 ",
                    "mrkt_deal_tp": "  +0009.00 ",
                    "rsrv_tp": "  +00010.00 ",
                    "orig_ord_no": "  +00011.00 ",
                    "stk_nm": "  +00012.00 ",
                    "dcd_tp_nm": "  +00013.00 ",
                    "crd_deal_tp": "  +00014.00 ",
                    "cntr_qty": "  +00015.00 ",
                    "cntr_uv": "  +00016.00 ",
                    "ord_remnq": "  +00017.00 ",
                    "comm_ord_tp": "  +00018.00 ",
                    "mdfy_cncl_tp": "  +00019.00 ",
                    "dmst_stex_tp": "  +00020.00 ",
                    "cond_uv": "  +00021.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.kt50075(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} acnt_ord_oso_prst {
        stk_bond_tp, ord_no, stk_cd, trde_tp, io_tp_nm, ord_qty, ord_uv, cnfm_qty,
        data_send_end_tp, mrkt_deal_tp, rsrv_tp, orig_ord_no, stk_nm, dcd_tp_nm, crd_deal_tp,
        cntr_qty, cntr_uv, ord_remnq, comm_ord_tp, mdfy_cncl_tp, dmst_stex_tp, cond_uv,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "kt50075");
    assert_eq!(recorded[0].path, "/api/dostk/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    let mut omitted = request.clone();
    omitted.dmst_stex_tp = None;
    assert!(omitted.validate().is_ok());
    assert!(
        serde_json::to_value(omitted)
            .unwrap()
            .get("dmst_stex_tp")
            .is_none()
    );

    accept_field!(request, stk_cd: [None, Some("".into()), Some("M04020000".into()), Some("M04020100".into())]);
    reject_fields!(request,
        ord_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        qry_tp: [Some("X".repeat(2)), Some("?".into())],
        mrkt_deal_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_bond_tp: [" ".into(), "X".repeat(2), "?".into()],
        sell_tp: [" ".into(), "X".repeat(2), "?".into()],
        stk_cd: [Some(" ".into()), Some("M04020200".into()), Some("X".repeat(13))],
        fr_ord_no: [Some("X".repeat(8))],
        dmst_stex_tp: [
            Some("X".repeat(7)), Some("?".into()), Some("%".into()),
            Some("NXT".into()), Some("SOR".into()), Some("".into()),
        ],
    );
}

#[tokio::test]
async fn mock_usa21670_contract() {
    let wire_request = json!({"from": "20261012", "to": "20261013"});
    let request = checked_request!(
        wire_request,
        Usa21670Request {
            from: "20261012".into(),
            to: "20261013".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "base_dt": "  +0000.00 ",
                    "stk_evlta": "  +0001.00 ",
                    "pl_amt": "  +0002.00 ",
                    "dvid_amt": "  +0003.00 ",
                    "cmsn_tax": "  +0004.00 ",
                    "acum_pl_amt": "  +0005.00 ",
                    "pymn_amt": "  +0006.00 ",
                    "dast": "  +0007.00 ",
                    "dly_amt": "  +0008.00 ",
                    "sell_amt": "  +0009.00 ",
                    "buy_amt": "  +00010.00 ",
                    "prft_rt": "  +00011.00 ",
                    "frgn_stk_outq_amt": "  +00012.00 ",
                    "frgn_stk_inq_amt": "  +00013.00 ",
                    "ina_amt": "  +00014.00 ",
                    "exrt": "  +00015.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.usa21670(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        base_dt, stk_evlta, pl_amt, dvid_amt, cmsn_tax, acum_pl_amt, pymn_amt, dast, dly_amt,
        sell_amt, buy_amt, prft_rt, frgn_stk_outq_amt, frgn_stk_inq_amt, ina_amt, exrt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "usa21670");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, from, to);
    reject_fields!(request,
        from: [" ".into(), "20261399".into()],
        to: [" ".into(), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_usa21680_contract() {
    let wire_request = json!({"from": "202610", "to": "202611"});
    let request = checked_request!(
        wire_request,
        Usa21680Request {
            from: "202610".into(),
            to: "202611".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "base_dt": "  +0000.00 ",
                    "stk_evlta": "  +0001.00 ",
                    "pl_amt": "  +0002.00 ",
                    "dvid_amt": "  +0003.00 ",
                    "cmsn_tax": "  +0004.00 ",
                    "acum_pl_amt": "  +0005.00 ",
                    "pymn_amt": "  +0006.00 ",
                    "dast": "  +0007.00 ",
                    "dly_amt": "  +0008.00 ",
                    "sell_amt": "  +0009.00 ",
                    "buy_amt": "  +00010.00 ",
                    "prft_rt": "  +00011.00 ",
                    "frgn_stk_outq_amt": "  +00012.00 ",
                    "frgn_stk_inq_amt": "  +00013.00 ",
                    "ina_amt": "  +00014.00 ",
                    "exrt": "  +00015.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.usa21680(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        base_dt, stk_evlta, pl_amt, dvid_amt, cmsn_tax, acum_pl_amt, pymn_amt, dast, dly_amt,
        sell_amt, buy_amt, prft_rt, frgn_stk_outq_amt, frgn_stk_inq_amt, ina_amt, exrt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "usa21680");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, from, to);
    reject_fields!(request,
        from: [" ".into(), "20261399".into(), "202613".into()],
        to: [" ".into(), "20261399".into(), "202613".into()],
    );
}

#[tokio::test]
async fn mock_usa21690_contract() {
    let wire_request = json!({"from": "2026", "to": "2027"});
    let request = checked_request!(
        wire_request,
        Usa21690Request {
            from: "2026".into(),
            to: "2027".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "base_dt": "  +0000.00 ",
                    "stk_evlta": "  +0001.00 ",
                    "pl_amt": "  +0002.00 ",
                    "dvid_amt": "  +0003.00 ",
                    "cmsn_tax": "  +0004.00 ",
                    "acum_pl_amt": "  +0005.00 ",
                    "pymn_amt": "  +0006.00 ",
                    "dast": "  +0007.00 ",
                    "dly_amt": "  +0008.00 ",
                    "sell_amt": "  +0009.00 ",
                    "buy_amt": "  +00010.00 ",
                    "prft_rt": "  +00011.00 ",
                    "frgn_stk_outq_amt": "  +00012.00 ",
                    "frgn_stk_inq_amt": "  +00013.00 ",
                    "ina_amt": "  +00014.00 ",
                    "exrt": "  +00015.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.usa21690(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        base_dt, stk_evlta, pl_amt, dvid_amt, cmsn_tax, acum_pl_amt, pymn_amt, dast, dly_amt,
        sell_amt, buy_amt, prft_rt, frgn_stk_outq_amt, frgn_stk_inq_amt, ina_amt, exrt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "usa21690");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, from, to);
    reject_fields!(request,
        from: [" ".into(), "20261399".into(), "0000".into()],
        to: [" ".into(), "20261399".into(), "0000".into()],
    );
}

#[tokio::test]
async fn mock_usa21730_contract() {
    let wire_request =
        json!({"from": "20261012", "to": "20261013", "stex_tp": "NA", "stk_cd": "AAPL"});
    let request = checked_request!(
        wire_request,
        Usa21730Request {
            from: "20261012".into(),
            to: "20261013".into(),
            stex_tp: Some("NA".into()),
            stk_cd: "AAPL".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stk_cd": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "frst_base_dt": "  +0002.00 ",
                    "last_base_dt": "  +0003.00 ",
                    "pl_amt": "  +0004.00 ",
                    "prft_rt": "  +0005.00 ",
                    "frst_stk_evlta": "  +0006.00 ",
                    "last_stk_evlta": "  +0007.00 ",
                    "frst_qty": "  +0008.00 ",
                    "last_qty": "  +0009.00 ",
                    "buy_qty": "  +00010.00 ",
                    "sell_qty": "  +00011.00 ",
                    "buy_amt": "  +00012.00 ",
                    "sell_amt": "  +00013.00 ",
                    "frgn_stk_inq_amt": "  +00014.00 ",
                    "frgn_stk_outq_amt": "  +00015.00 ",
                    "cmsn_tax": "  +00016.00 ",
                    "dvid_amt": "  +00017.00 ",
                    "crnc_code": "  +00018.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.usa21730(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        stk_cd, stk_nm, frst_base_dt, last_base_dt, pl_amt, prft_rt, frst_stk_evlta,
        last_stk_evlta, frst_qty, last_qty, buy_qty, sell_qty, buy_amt, sell_amt,
        frgn_stk_inq_amt, frgn_stk_outq_amt, cmsn_tax, dvid_amt, crnc_code,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "usa21730");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, from, to);
    reject_fields!(request,
        from: [" ".into(), "20261399".into()],
        to: [" ".into(), "20261399".into()],
        stex_tp: [Some("?".into())],
        stk_cd: [" ".into()],
    );
}

#[tokio::test]
async fn mock_usa21731_contract() {
    let wire_request = json!({"from": "202610", "to": "202611", "stex_tp": "NA", "stk_cd": "AAPL"});
    let request = checked_request!(
        wire_request,
        Usa21731Request {
            from: "202610".into(),
            to: "202611".into(),
            stex_tp: Some("NA".into()),
            stk_cd: "AAPL".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stk_cd": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "frst_base_dt": "  +0002.00 ",
                    "last_base_dt": "  +0003.00 ",
                    "pl_amt": "  +0004.00 ",
                    "prft_rt": "  +0005.00 ",
                    "frst_stk_evlta": "  +0006.00 ",
                    "last_stk_evlta": "  +0007.00 ",
                    "frst_qty": "  +0008.00 ",
                    "last_qty": "  +0009.00 ",
                    "buy_qty": "  +00010.00 ",
                    "sell_qty": "  +00011.00 ",
                    "buy_amt": "  +00012.00 ",
                    "sell_amt": "  +00013.00 ",
                    "frgn_stk_inq_amt": "  +00014.00 ",
                    "frgn_stk_outq_amt": "  +00015.00 ",
                    "cmsn_tax": "  +00016.00 ",
                    "dvid_amt": "  +00017.00 ",
                    "crnc_code": "  +00018.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.usa21731(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        stk_cd, stk_nm, frst_base_dt, last_base_dt, pl_amt, prft_rt, frst_stk_evlta,
        last_stk_evlta, frst_qty, last_qty, buy_qty, sell_qty, buy_amt, sell_amt,
        frgn_stk_inq_amt, frgn_stk_outq_amt, cmsn_tax, dvid_amt, crnc_code,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "usa21731");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, from, to);
    reject_fields!(request,
        from: [" ".into(), "20261399".into(), "202613".into()],
        to: [" ".into(), "20261399".into(), "202613".into()],
        stex_tp: [Some("?".into())],
        stk_cd: [" ".into()],
    );
}

#[tokio::test]
async fn mock_usa21732_contract() {
    let wire_request = json!({"from": "2026", "to": "2027", "stex_tp": "NA", "stk_cd": "AAPL"});
    let request = checked_request!(
        wire_request,
        Usa21732Request {
            from: "2026".into(),
            to: "2027".into(),
            stex_tp: Some("NA".into()),
            stk_cd: "AAPL".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stk_cd": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "frst_base_dt": "  +0002.00 ",
                    "last_base_dt": "  +0003.00 ",
                    "pl_amt": "  +0004.00 ",
                    "prft_rt": "  +0005.00 ",
                    "frst_stk_evlta": "  +0006.00 ",
                    "last_stk_evlta": "  +0007.00 ",
                    "frst_qty": "  +0008.00 ",
                    "last_qty": "  +0009.00 ",
                    "buy_qty": "  +00010.00 ",
                    "sell_qty": "  +00011.00 ",
                    "buy_amt": "  +00012.00 ",
                    "sell_amt": "  +00013.00 ",
                    "frgn_stk_inq_amt": "  +00014.00 ",
                    "frgn_stk_outq_amt": "  +00015.00 ",
                    "cmsn_tax": "  +00016.00 ",
                    "dvid_amt": "  +00017.00 ",
                    "crnc_code": "  +00018.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.usa21732(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        stk_cd, stk_nm, frst_base_dt, last_base_dt, pl_amt, prft_rt, frst_stk_evlta,
        last_stk_evlta, frst_qty, last_qty, buy_qty, sell_qty, buy_amt, sell_amt,
        frgn_stk_inq_amt, frgn_stk_outq_amt, cmsn_tax, dvid_amt, crnc_code,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "usa21732");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, from, to);
    reject_fields!(request,
        from: [" ".into(), "20261399".into(), "0000".into()],
        to: [" ".into(), "20261399".into(), "0000".into()],
        stex_tp: [Some("?".into())],
        stk_cd: [" ".into()],
    );
}

#[tokio::test]
async fn mock_ust21050_contract() {
    let wire_request =
        json!({"ord_dt": "20261012", "slby_tp": "0", "stex_tp": "ND", "stk_cd": "AAPL"});
    let request = checked_request!(
        wire_request,
        Ust21050Request {
            ord_dt: Some("20261012".into()),
            slby_tp: Some("0".into()),
            stex_tp: Some("ND".into()),
            stk_cd: Some("AAPL".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "ord_cntr_tp": "  +0000.00 ",
                    "ord_no": "  +0001.00 ",
                    "orig_ord_no": "  +0002.00 ",
                    "stex_nm": "  +0003.00 ",
                    "crnc_code": "  +0004.00 ",
                    "stk_cd": "  +0005.00 ",
                    "frgn_stk_nm": "  +0006.00 ",
                    "frgn_trde_tp": "  +0007.00 ",
                    "frgn_trde_nm": "  +0008.00 ",
                    "slby_tp": "  +0009.00 ",
                    "slby_tp_nm": "  +00010.00 ",
                    "ord_qty": "  +00011.00 ",
                    "ord_uv": "  +00012.00 ",
                    "stop_pric": "  +00013.00 ",
                    "cntr_qty": "  +00014.00 ",
                    "cntr_uv": "  +00015.00 ",
                    "mdfy_qty": "  +00016.00 ",
                    "mdfy_uv": "  +00017.00 ",
                    "cncl_qty": "  +00018.00 ",
                    "ord_remnq": "  +00019.00 ",
                    "ord_time": "  +00020.00 ",
                    "ord_resp_time": "  +00021.00 ",
                    "ord_stat": "  +00022.00 ",
                    "rsrv_tp": "  +00023.00 ",
                    "natn_nm": "  +00024.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21050(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        ord_cntr_tp, ord_no, orig_ord_no, stex_nm, crnc_code, stk_cd, frgn_stk_nm,
        frgn_trde_tp, frgn_trde_nm, slby_tp, slby_tp_nm, ord_qty, ord_uv, stop_pric, cntr_qty,
        cntr_uv, mdfy_qty, mdfy_uv, cncl_qty, ord_remnq, ord_time, ord_resp_time, ord_stat,
        rsrv_tp, natn_nm,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21050");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        ord_dt: [Some("X".repeat(9)), Some("20261399".into())],
        slby_tp: [Some("X".repeat(2)), Some("?".into())],
        stex_tp: [Some("X".repeat(3)), Some("?".into())],
        stk_cd: [Some("X".repeat(13))],
    );
}

#[tokio::test]
async fn mock_ust21070_contract() {
    let wire_request = json!({"stex_tp": "ND", "stk_cd": "AAPL"});
    let request = checked_request!(
        wire_request,
        Ust21070Request {
            stex_tp: Some("ND".into()),
            stk_cd: Some("AAPL".into())
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "crnc_code": "  -0000.00 ",
            "tot_evlt_amt": "  -0001.00 ",
            "tot_prch_amt": "  -0002.00 ",
            "tot_pl_amt": "  -0003.00 ",
            "tot_pl_rt": "  -0004.00 ",
            "tdy_book_amt": "  -0005.00 ",
            "tdy_pl_amt": "  -0006.00 ",
            "tdy_pl_rt": "  -0007.00 ",
            "tot_evlt_amt_krw": "  -0008.00 ",
            "tot_prch_amt_krw": "  -0009.00 ",
            "tot_pl_amt_krw": "  -00010.00 ",
            "tdy_book_amt_krw": "  -00011.00 ",
            "tdy_pl_amt_krw": "  -00012.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stex_nm": "  +0000.00 ",
                    "crnc_code": "  +0001.00 ",
                    "stk_cd": "  +0002.00 ",
                    "frgn_stk_nm": "  +0003.00 ",
                    "qty": "  +0004.00 ",
                    "poss_qty": "  +0005.00 ",
                    "sell_alowq": "  +0006.00 ",
                    "pred_cntr_sellq": "  +0007.00 ",
                    "pred_cntr_buyq": "  +0008.00 ",
                    "tdy_cntr_sellq": "  +0009.00 ",
                    "tdy_cntr_buyq": "  +00010.00 ",
                    "frgn_stk_book_uv": "  +00011.00 ",
                    "now_pric": "  +00012.00 ",
                    "evlt_amt": "  +00013.00 ",
                    "pl_amt": "  +00014.00 ",
                    "pl_rt": "  +00015.00 ",
                    "evlt_amt_krw": "  +00016.00 ",
                    "pl_amt_krw": "  +00017.00 ",
                    "natn_nm": "  +00018.00 ",
                    "exch_rate": "  +00019.00 ",
                    "frgn_stk_book_uv_krw": "  +00020.00 ",
                    "now_pric_krw": "  +00021.00 ",
                    "frgn_stk_book_amt": "  +00022.00 ",
                    "frgn_stk_book_amt_krw": "  +00023.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21070(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        crnc_code, tot_evlt_amt, tot_prch_amt, tot_pl_amt, tot_pl_rt, tdy_book_amt,
        tdy_pl_amt, tdy_pl_rt, tot_evlt_amt_krw, tot_prch_amt_krw, tot_pl_amt_krw,
        tdy_book_amt_krw, tdy_pl_amt_krw,
    } result_list {
        stex_nm, crnc_code, stk_cd, frgn_stk_nm, qty, poss_qty, sell_alowq, pred_cntr_sellq,
        pred_cntr_buyq, tdy_cntr_sellq, tdy_cntr_buyq, frgn_stk_book_uv, now_pric, evlt_amt,
        pl_amt, pl_rt, evlt_amt_krw, pl_amt_krw, natn_nm, exch_rate, frgn_stk_book_uv_krw,
        now_pric_krw, frgn_stk_book_amt, frgn_stk_book_amt_krw,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21070");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        stex_tp: [Some("X".repeat(3)), Some("?".into())],
        stk_cd: [Some("X".repeat(13))],
    );
}

#[tokio::test]
async fn mock_ust21110_contract() {
    let wire_request = json!({});
    let request: Ust21110Request = serde_json::from_value(wire_request.clone()).unwrap();
    let body: Value = serde_json::from_str(
        r#"{
            "krw_entra": "  -0000.00 ",
            "ch_uncla": "  -0001.00 ",
            "etc_loana": "  -0002.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "crnc_code": "  +0000.00 ",
                    "crnc_nm": "  +0001.00 ",
                    "fc_entra": "  +0002.00 ",
                    "fc_pymn_alowa": "  +0003.00 ",
                    "futr_repl_profa": "  +0004.00 ",
                    "fc_booka": "  +0005.00 ",
                    "fc_ord_alowa": "  +0006.00 ",
                    "futr_profa_booka": "  +0007.00 ",
                    "fc_ch_uncla": "  +0008.00 ",
                    "fc_etc_loana": "  +0009.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21110(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { krw_entra, ch_uncla, etc_loana } result_list {
        crnc_code, crnc_nm, fc_entra, fc_pymn_alowa, futr_repl_profa, fc_booka, fc_ord_alowa,
        futr_profa_booka, fc_ch_uncla, fc_etc_loana,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21110");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);
}

#[tokio::test]
async fn mock_ust21111_contract() {
    let wire_request = json!({});
    let request: Ust21111Request = serde_json::from_value(wire_request.clone()).unwrap();
    let body: Value = serde_json::from_str(r#"{"rgst_abnd_tp": "  -0000.00 ", "krw_pymn_alow_amt": "  -0001.00 ", "krw_repl_abnd_amt": "  -0002.00 ", "return_code": 0, "unreviewed_marker": "preserved"}"#).unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21111(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { rgst_abnd_tp, krw_pymn_alow_amt, krw_repl_abnd_amt });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21111");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);
}

#[tokio::test]
async fn mock_ust21120_contract() {
    let wire_request = json!({"cmsn_incl_tp": "0", "exrt_tp": "2"});
    let request = checked_request!(
        wire_request,
        Ust21120Request {
            cmsn_incl_tp: Some("0".into()),
            exrt_tp: Some("2".into())
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "won_entr": "  -0000.00 ",
            "aset_evlt_amt": "  -0001.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "crnc_code": "  +0000.00 ",
                    "fx_entr": "  +0001.00 ",
                    "evlt_amt": "  +0002.00 ",
                    "crnc_rt": "  +0003.00 ",
                    "chg_entr": "  +0004.00 ",
                    "chg_evlt_amt": "  +0005.00 ",
                    "evlt_amt_wght": "  +0006.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21120(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { won_entr, aset_evlt_amt } result_list {
        crnc_code, fx_entr, evlt_amt, crnc_rt, chg_entr, chg_evlt_amt, evlt_amt_wght,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21120");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        cmsn_incl_tp: [Some("X".repeat(2)), Some("?".into())],
        exrt_tp: [Some("X".repeat(2)), Some("?".into())],
    );
}

#[tokio::test]
async fn mock_ust21121_contract() {
    let wire_request = json!({"cmsn_incl_tp": "0", "exrt_tp": "2"});
    let request = checked_request!(
        wire_request,
        Ust21121Request {
            cmsn_incl_tp: Some("0".into()),
            exrt_tp: Some("2".into())
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "natn_nm": "  +0000.00 ",
                    "stex_nm": "  +0001.00 ",
                    "crnc_code": "  +0002.00 ",
                    "crnc_nm": "  +0003.00 ",
                    "evlt_amt": "  +0004.00 ",
                    "chg_evlt_amt": "  +0005.00 ",
                    "pl_rt": "  +0006.00 ",
                    "pl_amt": "  +0007.00 ",
                    "chg_profit_amt": "  +0008.00 ",
                    "evlt_amt_wght": "  +0009.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21121(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        natn_nm, stex_nm, crnc_code, crnc_nm, evlt_amt, chg_evlt_amt, pl_rt, pl_amt,
        chg_profit_amt, evlt_amt_wght,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21121");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        cmsn_incl_tp: [Some("X".repeat(2)), Some("?".into())],
        exrt_tp: [Some("X".repeat(2)), Some("?".into())],
    );
}

#[tokio::test]
async fn mock_ust21131_contract() {
    let wire_request = json!({"base_dt": "20261012"});
    let request = checked_request!(
        wire_request,
        Ust21131Request {
            base_dt: "20261012".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "natn_nm": "  +0000.00 ",
                    "stex_nm": "  +0001.00 ",
                    "crnc_code": "  +0002.00 ",
                    "crnc_nm": "  +0003.00 ",
                    "evlt_amt": "  +0004.00 ",
                    "chg_evlt_amt": "  +0005.00 ",
                    "pl_rt": "  +0006.00 ",
                    "pl_amt": "  +0007.00 ",
                    "chg_profit_amt": "  +0008.00 ",
                    "evlt_amt_wght": "  +0009.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21131(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        natn_nm, stex_nm, crnc_code, crnc_nm, evlt_amt, chg_evlt_amt, pl_rt, pl_amt,
        chg_profit_amt, evlt_amt_wght,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21131");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        base_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_ust21132_contract() {
    let wire_request = json!({"base_dt": "20261012"});
    let request = checked_request!(
        wire_request,
        Ust21132Request {
            base_dt: "20261012".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "won_entr": "  -0000.00 ",
            "tot_evlt_amt": "  -0001.00 ",
            "book_amt": "  -0002.00 ",
            "tot_pl": "  -0003.00 ",
            "tot_pl_rt": "  -0004.00 ",
            "aset_evlt_amt": "  -0005.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "crnc_code": "  +0000.00 ",
                    "fx_entr": "  +0001.00 ",
                    "evlt_amt": "  +0002.00 ",
                    "crnc_rt": "  +0003.00 ",
                    "chg_entr": "  +0004.00 ",
                    "chg_evlt_amt": "  +0005.00 ",
                    "evlt_amt_wght": "  +0006.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21132(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        won_entr, tot_evlt_amt, book_amt, tot_pl, tot_pl_rt, aset_evlt_amt,
    } result_list {
        crnc_code, fx_entr, evlt_amt, crnc_rt, chg_entr, chg_evlt_amt, evlt_amt_wght,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21132");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        base_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_ust21150_contract() {
    let wire_request = json!({
        "ord_dt": "20261012",
        "query_tp": "1",
        "slby_tp": "0",
        "stex_tp": "ND",
        "stk_cd": "AAPL",
        "oppo_trde_tp": "%",
        "fr_ord_no": "000000012"
    });
    let request = checked_request!(
        wire_request,
        Ust21150Request {
            ord_dt: Some("20261012".into()),
            query_tp: "1".into(),
            slby_tp: "0".into(),
            stex_tp: Some("ND".into()),
            stk_cd: Some("AAPL".into()),
            oppo_trde_tp: Some("%".into()),
            fr_ord_no: Some("000000012".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "ord_no": "  +0000.00 ",
                    "crnc_code": "  +0001.00 ",
                    "stk_cd": "  +0002.00 ",
                    "isin_code": "  +0003.00 ",
                    "frgn_trde_tp": "  +0004.00 ",
                    "ord_qty": "  +0005.00 ",
                    "cntr_qty": "  +0006.00 ",
                    "mdfy_qty": "  +0007.00 ",
                    "cncl_qty": "  +0008.00 ",
                    "frgn_msg_code": "  +0009.00 ",
                    "rsrv_tp": "  +00010.00 ",
                    "oppo_trde_tp_nm": "  +00011.00 ",
                    "comm_ord_tp_nm": "  +00012.00 ",
                    "ord_time": "  +00013.00 ",
                    "crnc_nm": "  +00014.00 ",
                    "stex_nm": "  +00015.00 ",
                    "frgn_stk_nm": "  +00016.00 ",
                    "slby_tp_nm": "  +00017.00 ",
                    "ord_uv": "  +00018.00 ",
                    "stop_pric": "  +00019.00 ",
                    "cntr_uv": "  +00020.00 ",
                    "mdfy_uv": "  +00021.00 ",
                    "ord_remnq": "  +00022.00 ",
                    "ord_stat_nm": "  +00023.00 ",
                    "text1": "  +00024.00 ",
                    "inpt_chnl_tp": "  +00025.00 ",
                    "ord_resp_time": "  +00026.00 ",
                    "cntr_time": "  +00027.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21150(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        ord_no, crnc_code, stk_cd, isin_code, frgn_trde_tp, ord_qty, cntr_qty, mdfy_qty,
        cncl_qty, frgn_msg_code, rsrv_tp, oppo_trde_tp_nm, comm_ord_tp_nm, ord_time, crnc_nm,
        stex_nm, frgn_stk_nm, slby_tp_nm, ord_uv, stop_pric, cntr_uv, mdfy_uv, ord_remnq,
        ord_stat_nm, text1, inpt_chnl_tp, ord_resp_time, cntr_time,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21150");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    accept_field!(request, fr_ord_no: [None]);
    reject_fields!(request,
        ord_dt: [Some("X".repeat(9)), Some("20261399".into())],
        query_tp: [" ".into(), "X".repeat(2), "?".into()],
        slby_tp: [" ".into(), "X".repeat(2), "?".into()],
        stex_tp: [Some("X".repeat(3)), Some("?".into())],
        stk_cd: [Some("X".repeat(13))],
        oppo_trde_tp: [Some("X".repeat(2)), Some("?".into())],
        fr_ord_no: [Some("".into()), Some("00000012".into()), Some("00000001A".into()), Some("0000000012".into()), Some("X".repeat(10))],
    );
}

#[tokio::test]
async fn mock_ust21160_contract() {
    let wire_request = json!({});
    let request: Ust21160Request = serde_json::from_value(wire_request.clone()).unwrap();
    let body: Value = serde_json::from_str(
        r#"{
            "won_entr": "  -0000.00 ",
            "won_dfr_amt": "  -0001.00 ",
            "won_etc_loana": "  -0002.00 ",
            "krw_ord_set_amt": "  -0003.00 ",
            "usd_exch_rate": "  -0004.00 ",
            "d0_setl_dt": "  -0005.00 ",
            "d0_won_conv_alow_ch": "  -0006.00 ",
            "d0_usd_fx_entr": "  -0007.00 ",
            "d1_setl_dt": "  -0008.00 ",
            "d1_won_conv_alow_ch": "  -0009.00 ",
            "d1_usd_fx_entr": "  -00010.00 ",
            "d1_usd_exct_amt": "  -00011.00 ",
            "d1_usd_buy_excta": "  -00012.00 ",
            "d1_usd_sell_excta": "  -00013.00 ",
            "d2_setl_dt": "  -00014.00 ",
            "d2_won_conv_alow_ch": "  -00015.00 ",
            "d2_usd_fx_entr": "  -00016.00 ",
            "d2_usd_exct_amt": "  -00017.00 ",
            "d2_usd_buy_excta": "  -00018.00 ",
            "d2_usd_sell_excta": "  -00019.00 ",
            "d3_setl_dt": "  -00020.00 ",
            "d3_won_conv_alow_ch": "  -00021.00 ",
            "d3_usd_fx_entr": "  -00022.00 ",
            "d3_usd_exct_amt": "  -00023.00 ",
            "d3_usd_buy_excta": "  -00024.00 ",
            "d3_usd_sell_excta": "  -00025.00 ",
            "d4_setl_dt": "  -00026.00 ",
            "d4_won_conv_alow_ch": "  -00027.00 ",
            "d4_usd_fx_entr": "  -00028.00 ",
            "d4_usd_exct_amt": "  -00029.00 ",
            "d4_usd_buy_excta": "  -00030.00 ",
            "d4_usd_sell_excta": "  -00031.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21160(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        won_entr, won_dfr_amt, won_etc_loana, krw_ord_set_amt, usd_exch_rate, d0_setl_dt,
        d0_won_conv_alow_ch, d0_usd_fx_entr, d1_setl_dt, d1_won_conv_alow_ch, d1_usd_fx_entr,
        d1_usd_exct_amt, d1_usd_buy_excta, d1_usd_sell_excta, d2_setl_dt, d2_won_conv_alow_ch,
        d2_usd_fx_entr, d2_usd_exct_amt, d2_usd_buy_excta, d2_usd_sell_excta, d3_setl_dt,
        d3_won_conv_alow_ch, d3_usd_fx_entr, d3_usd_exct_amt, d3_usd_buy_excta,
        d3_usd_sell_excta, d4_setl_dt, d4_won_conv_alow_ch, d4_usd_fx_entr, d4_usd_exct_amt,
        d4_usd_buy_excta, d4_usd_sell_excta,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21160");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);
}

#[tokio::test]
async fn mock_ust21170_contract() {
    let wire_request = json!({"fc_krw_tp": "0"});
    let request = checked_request!(
        wire_request,
        Ust21170Request {
            fc_krw_tp: "0".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "crnc_code": "  -0000.00 ",
            "tot_evlt_amt": "  -0001.00 ",
            "tot_prch_amt": "  -0002.00 ",
            "tot_pl_amt": "  -0003.00 ",
            "tot_pl_rt": "  -0004.00 ",
            "tdy_pl_amt": "  -0005.00 ",
            "prsm_aseta_krw": "  -0006.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stex_nm": "  +0000.00 ",
                    "crnc_code": "  +0001.00 ",
                    "stk_cd": "  +0002.00 ",
                    "frgn_stk_nm": "  +0003.00 ",
                    "tdy_pl_amt": "  +0004.00 ",
                    "evlt_pl_amt": "  +0005.00 ",
                    "evlt_pl_rt": "  +0006.00 ",
                    "prch_uv": "  +0007.00 ",
                    "poss_qty": "  +0008.00 ",
                    "sell_alowq": "  +0009.00 ",
                    "now_pric": "  +00010.00 ",
                    "prch_amt": "  +00011.00 ",
                    "evlt_amt": "  +00012.00 ",
                    "prch_exrt": "  +00013.00 ",
                    "sell_exrt": "  +00014.00 ",
                    "krw_chg_dfrn_pl_amt": "  +00015.00 ",
                    "krw_chg_pl_amt": "  +00016.00 ",
                    "evlt_amt_cmsn": "  +00017.00 ",
                    "evlt_amt_tax": "  +00018.00 ",
                    "natn_nm": "  +00019.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21170(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        crnc_code, tot_evlt_amt, tot_prch_amt, tot_pl_amt, tot_pl_rt, tdy_pl_amt,
        prsm_aseta_krw,
    } result_list {
        stex_nm, crnc_code, stk_cd, frgn_stk_nm, tdy_pl_amt, evlt_pl_amt, evlt_pl_rt, prch_uv,
        poss_qty, sell_alowq, now_pric, prch_amt, evlt_amt, prch_exrt, sell_exrt,
        krw_chg_dfrn_pl_amt, krw_chg_pl_amt, evlt_amt_cmsn, evlt_amt_tax, natn_nm,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21170");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        fc_krw_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_ust21180_contract() {
    let wire_request = json!({
        "strt_dt": "20261012",
        "end_dt": "20261013",
        "slby_tp": "0",
        "stex_tp": "ND",
        "stk_cd": "AAPL",
        "oppo_trde_tp": "%"
    });
    let request = checked_request!(
        wire_request,
        Ust21180Request {
            strt_dt: "20261012".into(),
            end_dt: "20261013".into(),
            slby_tp: Some("0".into()),
            stex_tp: Some("ND".into()),
            stk_cd: Some("AAPL".into()),
            oppo_trde_tp: Some("%".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "ord_dt": "  +0000.00 ",
                    "ord_no": "  +0001.00 ",
                    "crnc_code": "  +0002.00 ",
                    "stk_cd": "  +0003.00 ",
                    "trde_tp": "  +0004.00 ",
                    "ord_qty": "  +0005.00 ",
                    "cntr_qty": "  +0006.00 ",
                    "mdfy_qty": "  +0007.00 ",
                    "cncl_qty": "  +0008.00 ",
                    "rsrv_tp": "  +0009.00 ",
                    "oppo_trde_tp_nm": "  +00010.00 ",
                    "inpt_chnl_tp_nm": "  +00011.00 ",
                    "ord_time": "  +00012.00 ",
                    "crnc_nm": "  +00013.00 ",
                    "stex_nm": "  +00014.00 ",
                    "stk_nm": "  +00015.00 ",
                    "slby_tp_nm": "  +00016.00 ",
                    "ord_uv": "  +00017.00 ",
                    "stop_pric": "  +00018.00 ",
                    "cntr_uv": "  +00019.00 ",
                    "mdfy_uv": "  +00020.00 ",
                    "ord_remnq": "  +00021.00 ",
                    "cntr_amt": "  +00022.00 ",
                    "comm_ord_tp_nm": "  +00023.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21180(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        ord_dt, ord_no, crnc_code, stk_cd, trde_tp, ord_qty, cntr_qty, mdfy_qty, cncl_qty,
        rsrv_tp, oppo_trde_tp_nm, inpt_chnl_tp_nm, ord_time, crnc_nm, stex_nm, stk_nm,
        slby_tp_nm, ord_uv, stop_pric, cntr_uv, mdfy_uv, ord_remnq, cntr_amt, comm_ord_tp_nm,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21180");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, strt_dt, end_dt);
    reject_fields!(request,
        strt_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        end_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        slby_tp: [Some("X".repeat(2)), Some("?".into())],
        stex_tp: [Some("?".into())],
        stk_cd: [Some("X".repeat(13))],
        oppo_trde_tp: [Some("X".repeat(2)), Some("?".into())],
    );
}

#[tokio::test]
async fn mock_ust21510_contract() {
    let wire_request = json!({"slby_tp": "0", "stex_tp": "1", "stk_cd": "AAPL"});
    let request = checked_request!(
        wire_request,
        Ust21510Request {
            slby_tp: Some("0".into()),
            stex_tp: Some("1".into()),
            stk_cd: Some("AAPL".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "ord_no": "  +0000.00 ",
                    "orig_ord_no": "  +0001.00 ",
                    "stex_nm": "  +0002.00 ",
                    "crnc_code": "  +0003.00 ",
                    "stk_cd": "  +0004.00 ",
                    "frgn_stk_nm": "  +0005.00 ",
                    "frgn_trde_tp": "  +0006.00 ",
                    "frgn_trde_nm": "  +0007.00 ",
                    "slby_tp": "  +0008.00 ",
                    "slby_tp_nm": "  +0009.00 ",
                    "ord_qty": "  +00010.00 ",
                    "ord_uv": "  +00011.00 ",
                    "stop_pric": "  +00012.00 ",
                    "cntr_qty": "  +00013.00 ",
                    "cntr_uv": "  +00014.00 ",
                    "cnfm_qty": "  +00015.00 ",
                    "ord_remnq": "  +00016.00 ",
                    "ord_time": "  +00017.00 ",
                    "ord_resp_time": "  +00018.00 ",
                    "ord_stat": "  +00019.00 ",
                    "rsrv_tp": "  +00020.00 ",
                    "natn_nm": "  +00021.00 ",
                    "cntr_time": "  +00022.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21510(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        ord_no, orig_ord_no, stex_nm, crnc_code, stk_cd, frgn_stk_nm, frgn_trde_tp,
        frgn_trde_nm, slby_tp, slby_tp_nm, ord_qty, ord_uv, stop_pric, cntr_qty, cntr_uv,
        cnfm_qty, ord_remnq, ord_time, ord_resp_time, ord_stat, rsrv_tp, natn_nm, cntr_time,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21510");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        slby_tp: [Some("X".repeat(2)), Some("?".into())],
        stex_tp: [Some("X".repeat(3))],
        stk_cd: [Some("X".repeat(13))],
    );
}

#[tokio::test]
async fn mock_ust21530_contract() {
    let wire_request = json!({"strt_dt": "20261012", "end_dt": "20261013", "fc_krw_tp": "0"});
    let request = checked_request!(
        wire_request,
        Ust21530Request {
            strt_dt: Some("20261012".into()),
            end_dt: Some("20261013".into()),
            fc_krw_tp: Some("0".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_sell_amt": "  -0000.00 ",
            "tot_buy_amt": "  -0001.00 ",
            "tot_cmsn_tax": "  -0002.00 ",
            "tot_exct_amt": "  -0003.00 ",
            "tot_pl_amt": "  -0004.00 ",
            "tot_pl_rt": "  -0005.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "sell_dt": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "frgn_stk_nm": "  +0002.00 ",
                    "sell_qty": "  +0003.00 ",
                    "avg_buy_uv": "  +0004.00 ",
                    "buy_amt": "  +0005.00 ",
                    "avg_sell_uv": "  +0006.00 ",
                    "sell_amt": "  +0007.00 ",
                    "cmsn_tax": "  +0008.00 ",
                    "pl_amt": "  +0009.00 ",
                    "pl_rt": "  +00010.00 ",
                    "prch_exrt": "  +00011.00 ",
                    "sell_exrt": "  +00012.00 ",
                    "krw_chg_dfrn_pl_amt": "  +00013.00 ",
                    "krw_chg_pl_amt": "  +00014.00 ",
                    "comm_ord_tp": "  +00015.00 ",
                    "stex_nm": "  +00016.00 ",
                    "natn_nm": "  +00017.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21530(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tot_sell_amt, tot_buy_amt, tot_cmsn_tax, tot_exct_amt, tot_pl_amt, tot_pl_rt,
    } result_list {
        sell_dt, stk_cd, frgn_stk_nm, sell_qty, avg_buy_uv, buy_amt, avg_sell_uv, sell_amt,
        cmsn_tax, pl_amt, pl_rt, prch_exrt, sell_exrt, krw_chg_dfrn_pl_amt, krw_chg_pl_amt,
        comm_ord_tp, stex_nm, natn_nm,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21530");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, strt_dt, end_dt);
    reject_fields!(request,
        strt_dt: [Some("X".repeat(9)), Some("20261399".into())],
        end_dt: [Some("X".repeat(9)), Some("20261399".into())],
        fc_krw_tp: [Some("X".repeat(2)), Some("?".into())],
    );
}

#[tokio::test]
async fn mock_ust21610_contract() {
    let wire_request = json!({"base_dt": "20261012", "qry_tp": "0", "fc_krw_tp": "1"});
    let request = checked_request!(
        wire_request,
        Ust21610Request {
            base_dt: Some("20261012".into()),
            qry_tp: "0".into(),
            fc_krw_tp: "1".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_sell_amt": "  -0000.00 ",
            "tot_buy_amt": "  -0001.00 ",
            "tot_cmsn_altx": "  -0002.00 ",
            "tot_exct_amt": "  -0003.00 ",
            "tot_pl_amt": "  -0004.00 ",
            "tot_pl_rt": "  -0005.00 ",
            "exch_rate": "  -0006.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stex_nm": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "stk_nm": "  +0002.00 ",
                    "tdy_avg_buy_uv": "  +0003.00 ",
                    "tdy_buyq": "  +0004.00 ",
                    "tdy_buy_amt": "  +0005.00 ",
                    "tdy_avg_sell_uv": "  +0006.00 ",
                    "tdy_sellq": "  +0007.00 ",
                    "tdy_sell_amt": "  +0008.00 ",
                    "cmsn_altx": "  +0009.00 ",
                    "pl_amt": "  +00010.00 ",
                    "pl_rt": "  +00011.00 ",
                    "bf_prch_uv": "  +00012.00 ",
                    "exch_rate": "  +00013.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21610(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tot_sell_amt, tot_buy_amt, tot_cmsn_altx, tot_exct_amt, tot_pl_amt, tot_pl_rt,
        exch_rate,
    } result_list {
        stex_nm, stk_cd, stk_nm, tdy_avg_buy_uv, tdy_buyq, tdy_buy_amt, tdy_avg_sell_uv,
        tdy_sellq, tdy_sell_amt, cmsn_altx, pl_amt, pl_rt, bf_prch_uv, exch_rate,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21610");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        base_dt: [Some("X".repeat(9)), Some("20261399".into())],
        qry_tp: [" ".into(), "X".repeat(2), "?".into()],
        fc_krw_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_ust21620_contract() {
    let wire_request = json!({"stex_tp": "NA", "stk_cd": "AAPL", "fc_krw_tp": "0"});
    let request = checked_request!(
        wire_request,
        Ust21620Request {
            stex_tp: Some("NA".into()),
            stk_cd: Some("AAPL".into()),
            fc_krw_tp: "0".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stex_nm": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "stk_nm": "  +0002.00 ",
                    "slby_tp_nm": "  +0003.00 ",
                    "crnc_code": "  +0004.00 ",
                    "cntr_uv": "  +0005.00 ",
                    "cntr_qty": "  +0006.00 ",
                    "engg_amt": "  +0007.00 ",
                    "cmsn": "  +0008.00 ",
                    "altx": "  +0009.00 ",
                    "exct_amt": "  +00010.00 ",
                    "exch_rate": "  +00011.00 ",
                    "natn_nm": "  +00012.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21620(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {} result_list {
        stex_nm, stk_cd, stk_nm, slby_tp_nm, crnc_code, cntr_uv, cntr_qty, engg_amt, cmsn,
        altx, exct_amt, exch_rate, natn_nm,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21620");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        stex_tp: [Some("X".repeat(3)), Some("?".into())],
        stk_cd: [Some("X".repeat(13))],
        fc_krw_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_ust21630_contract() {
    let wire_request = json!({"stex_tp": "ND", "stk_cd": "AAPL", "fc_krw_tp": "0"});
    let request = checked_request!(
        wire_request,
        Ust21630Request {
            stex_tp: Some("ND".into()),
            stk_cd: Some("AAPL".into()),
            fc_krw_tp: "0".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_tdy_pl_amt": "  -0000.00 ",
            "tot_tdy_pl_amt_krw": "  -0001.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stex_nm": "  +0000.00 ",
                    "stk_cd": "  +0001.00 ",
                    "stk_nm": "  +0002.00 ",
                    "crnc_code": "  +0003.00 ",
                    "cntr_sellq": "  +0004.00 ",
                    "avg_buy_uv": "  +0005.00 ",
                    "cntr_sella": "  +0006.00 ",
                    "tdy_pl_amt": "  +0007.00 ",
                    "pl_rt": "  +0008.00 ",
                    "cmsn": "  +0009.00 ",
                    "altx": "  +00010.00 ",
                    "exch_rate": "  +00011.00 ",
                    "natn_nm": "  +00012.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21630(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { tot_tdy_pl_amt, tot_tdy_pl_amt_krw } result_list {
        stex_nm, stk_cd, stk_nm, crnc_code, cntr_sellq, avg_buy_uv, cntr_sella, tdy_pl_amt,
        pl_rt, cmsn, altx, exch_rate, natn_nm,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21630");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        stex_tp: [Some("?".into())],
        stk_cd: [Some("X".repeat(13))],
        fc_krw_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_ust21640_contract() {
    let wire_request =
        json!({"stex_tp": "ND", "stk_cd": "AAPL", "cntr_dt": "20261012", "fc_krw_tp": "0"});
    let request = checked_request!(
        wire_request,
        Ust21640Request {
            stex_tp: Some("ND".into()),
            stk_cd: Some("AAPL".into()),
            cntr_dt: "20261012".into(),
            fc_krw_tp: "0".into(),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_pl_amt": "  -0000.00 ",
            "tot_pl_amt_krw": "  -0001.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "stex_nm": "  +0000.00 ",
                    "stk_nm": "  +0001.00 ",
                    "crnc_code": "  +0002.00 ",
                    "cntr_sellq": "  +0003.00 ",
                    "avg_buy_uv": "  +0004.00 ",
                    "cntr_sella": "  +0005.00 ",
                    "pl_amt": "  +0006.00 ",
                    "pl_rt": "  +0007.00 ",
                    "stk_cd": "  +0008.00 ",
                    "cmsn": "  +0009.00 ",
                    "altx": "  +00010.00 ",
                    "exch_rate": "  +00011.00 ",
                    "natn_nm": "  +00012.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21640(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, { tot_pl_amt, tot_pl_amt_krw } result_list {
        stex_nm, stk_nm, crnc_code, cntr_sellq, avg_buy_uv, cntr_sella, pl_amt, pl_rt, stk_cd,
        cmsn, altx, exch_rate, natn_nm,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21640");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    reject_fields!(request,
        stex_tp: [Some("?".into())],
        stk_cd: [Some("X".repeat(13))],
        cntr_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        fc_krw_tp: [" ".into(), "X".repeat(2), "?".into()],
    );
}

#[tokio::test]
async fn mock_ust21650_contract() {
    let wire_request = json!({"fr_dt": "20261012", "to_dt": "20261013"});
    let request = checked_request!(
        wire_request,
        Ust21650Request {
            fr_dt: "20261012".into(),
            to_dt: "20261013".into()
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "fr_entr": "  -0000.00 ",
            "fr_dfr_amt": "  -0001.00 ",
            "fr_etc_loana": "  -0002.00 ",
            "fr_fc_entr": "  -0003.00 ",
            "fr_fc_dfr_amt": "  -0004.00 ",
            "fr_fc_etc_loana": "  -0005.00 ",
            "fr_frgn_stk_evltv": "  -0006.00 ",
            "fr_tot_evltv": "  -0007.00 ",
            "to_entr": "  -0008.00 ",
            "to_dfr_amt": "  -0009.00 ",
            "to_etc_loana": "  -00010.00 ",
            "to_fc_entr": "  -00011.00 ",
            "to_fc_dfr_amt": "  -00012.00 ",
            "to_fc_etc_loana": "  -00013.00 ",
            "to_frgn_stk_evltv": "  -00014.00 ",
            "to_tot_evltv": "  -00015.00 ",
            "fc_rcpta": "  -00016.00 ",
            "fc_payma": "  -00017.00 ",
            "chg_rcpta": "  -00018.00 ",
            "chg_payma": "  -00019.00 ",
            "frgn_stk_inqa": "  -00020.00 ",
            "frgn_stk_outqa": "  -00021.00 ",
            "invt_bsamt": "  -00022.00 ",
            "evlt_profit": "  -00023.00 ",
            "profit_rate": "  -00024.00 ",
            "io_bsamt": "  -00025.00 ",
            "tern_rt": "  -00026.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved"
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21650(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        fr_entr, fr_dfr_amt, fr_etc_loana, fr_fc_entr, fr_fc_dfr_amt, fr_fc_etc_loana,
        fr_frgn_stk_evltv, fr_tot_evltv, to_entr, to_dfr_amt, to_etc_loana, to_fc_entr,
        to_fc_dfr_amt, to_fc_etc_loana, to_frgn_stk_evltv, to_tot_evltv, fc_rcpta, fc_payma,
        chg_rcpta, chg_payma, frgn_stk_inqa, frgn_stk_outqa, invt_bsamt, evlt_profit,
        profit_rate, io_bsamt, tern_rt,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21650");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, fr_dt, to_dt);
    reject_fields!(request,
        fr_dt: [" ".into(), "X".repeat(9), "20261399".into()],
        to_dt: [" ".into(), "X".repeat(9), "20261399".into()],
    );
}

#[tokio::test]
async fn mock_ust21660_contract() {
    let wire_request = json!({"strt_dt": "20261012", "end_dt": "20261013"});
    let request = checked_request!(
        wire_request,
        Ust21660Request {
            strt_dt: Some("20261012".into()),
            end_dt: Some("20261013".into()),
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_buy_amt": "  -0000.00 ",
            "tot_sell_amt": "  -0001.00 ",
            "tot_pl_amt": "  -0002.00 ",
            "tot_cmsn": "  -0003.00 ",
            "tot_tax": "  -0004.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "trde_dt": "  +0000.00 ",
                    "buy_amt": "  +0001.00 ",
                    "sell_amt": "  +0002.00 ",
                    "pl_amt": "  +0003.00 ",
                    "cmsn": "  +0004.00 ",
                    "tax": "  +0005.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21660(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tot_buy_amt, tot_sell_amt, tot_pl_amt, tot_cmsn, tot_tax,
    } result_list {
        trde_dt, buy_amt, sell_amt, pl_amt, cmsn, tax,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21660");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, strt_dt, end_dt);
    reject_fields!(request,
        strt_dt: [Some("X".repeat(9)), Some("20261399".into())],
        end_dt: [Some("X".repeat(9)), Some("20261399".into())],
    );
}

#[tokio::test]
async fn mock_ust21661_contract() {
    let wire_request = json!({"strt_dt": "202610", "end_dt": "202611"});
    let request = checked_request!(
        wire_request,
        Ust21661Request {
            strt_dt: Some("202610".into()),
            end_dt: Some("202611".into())
        }
    );
    let body: Value = serde_json::from_str(
        r#"{
            "tot_buy_amt": "  -0000.00 ",
            "tot_sell_amt": "  -0001.00 ",
            "tot_pl_amt": "  -0002.00 ",
            "tot_cmsn": "  -0003.00 ",
            "tot_tax": "  -0004.00 ",
            "return_code": 0,
            "unreviewed_marker": "preserved",
            "result_list": [
                {
                    "trde_dt": "  +0000.00 ",
                    "buy_amt": "  +0001.00 ",
                    "sell_amt": "  +0002.00 ",
                    "pl_amt": "  +0003.00 ",
                    "cmsn": "  +0004.00 ",
                    "tax": "  +0005.00 ",
                    "unreviewed_row_marker": "row-preserved"
                }
            ]
        }"#,
    )
    .unwrap();

    let (client, recorded) = client(body.clone());
    let pages = client.ust21661(&request).await.unwrap();

    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    wire_bindings!(pages[0].typed, body, {
        tot_buy_amt, tot_sell_amt, tot_pl_amt, tot_cmsn, tot_tax,
    } result_list {
        trde_dt, buy_amt, sell_amt, pl_amt, cmsn, tax,
    });

    let recorded = recorded.lock().unwrap();
    assert_eq!(recorded.len(), 1);
    assert_eq!(recorded[0].api_id, "ust21661");
    assert_eq!(recorded[0].path, "/api/us/acnt");
    assert_eq!(recorded[0].body, wire_request);
    drop(recorded);

    assert_period_order!(request, strt_dt, end_dt);
    reject_fields!(request,
        strt_dt: [Some("X".repeat(7)), Some("20261399".into()), Some("202613".into())],
        end_dt: [Some("X".repeat(7)), Some("20261399".into()), Some("202613".into())],
    );
}

// 통화코드 생략과 3바이트 입력은 허용하고 그 밖의 길이는 필드별 오류로 구분
#[test]
fn transaction_currency_code_requires_exactly_three_bytes_when_present() {
    let mut request: Kt00015Request = serde_json::from_value(json!({
        "strt_dt":"20260101", "end_dt":"20260131", "tp":"0",
        "gds_tp":"1", "dmst_stex_tp":"KRX"
    }))
    .unwrap();
    assert!(request.validate().is_ok());
    request.crnc_cd = Some("USD".into());
    assert!(request.validate().is_ok());

    for code in ["US", "USDX", "US가"] {
        request.crnc_cd = Some(code.into());
        assert!(
            matches!(
                request.validate(),
                Err(ClientError::InvalidRequest(
                    "crnc_cd must be exactly 3 bytes"
                ))
            ),
            "{code}"
        );
    }
}

// 빈 종목코드로 당일 실현손익 조회 시 전송 건수 0
#[tokio::test]
async fn invalid_account_request_is_rejected_before_transport() {
    let (client, recorded) = client(json!({"return_code": 0}));
    let request = Ka10077Request { stk_cd: "".into() };
    assert!(client.ka10077(&request).await.is_err());
    assert!(recorded.lock().unwrap().is_empty());
}

// 거래소·종목을 생략하면 빈 요청을 전송하고 누락된 평가금액과 잔고 목록은 None으로 유지
#[tokio::test]
async fn missing_optional_account_fields_are_not_fabricated() {
    let body: Value =
        serde_json::from_str(r#"{"return_code": 0, "unreviewed_marker": "retained"}"#).unwrap();
    let (client, recorded) = client(body.clone());
    let request = Ust21070Request {
        stex_tp: None,
        stk_cd: None,
    };
    let pages = client.ust21070(&request).await.unwrap();
    assert!(pages[0].typed.tot_evlt_amt.is_none());
    assert!(pages[0].typed.result_list.is_none());
    assert_eq!(pages[0].raw, body);
    assert_eq!(serde_json::to_value(&pages[0].typed).unwrap(), body);
    assert_eq!(recorded.lock().unwrap()[0].body, json!({}));
}

// 역순·13월·평년 2월 29일은 거부하고 윤일과 당일 조회용 빈 날짜는 허용
#[test]
fn account_calendar_periods_and_range_boundaries_are_checked() {
    let mut monthly = Usa21680Request {
        from: "202602".into(),
        to: "202601".into(),
    };
    assert!(monthly.validate().is_err());
    monthly.to = "202612".into();
    assert!(monthly.validate().is_ok());
    monthly.to = "202613".into();
    assert!(monthly.validate().is_err());
    let mut daily = Kt00002Request {
        start_dt: "20240229".into(),
        end_dt: "20240301".into(),
    };
    assert!(daily.validate().is_ok());
    daily.start_dt = "20230229".into();
    assert!(daily.validate().is_err());
    let blank_today = Ka10170Request {
        base_dt: Some("".into()),
        ottks_tp: "1".into(),
        ch_crd_tp: "0".into(),
    };
    assert!(blank_today.validate().is_ok());
}
