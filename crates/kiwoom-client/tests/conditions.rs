//! 직접 만든 합성 조건검색 RPC 프레임
//!
//! 네트워크나 인증 정보는 사용하지 않음

#![expect(
    clippy::unwrap_used,
    reason = "테스트에서만 호출하는 보조 함수와 모의 전송"
)]

use std::{
    collections::VecDeque,
    iter,
    sync::{Arc, Mutex},
};

use async_trait::async_trait;
use kiwoom_client::{
    ClientError, Secret,
    ws::{SessionOptions, WsReply, WsRequest, WsSession, WsTransport, conditions::*},
};
use serde_json::{Value, json};

struct MockSocket {
    responses: VecDeque<String>,
    sent: Arc<Mutex<Vec<Value>>>,
}

#[async_trait]
impl WsTransport for MockSocket {
    async fn send(&mut self, text: String) -> Result<(), ClientError> {
        self.sent
            .lock()
            .unwrap()
            .push(serde_json::from_str(&text).unwrap());
        Ok(())
    }
    async fn receive(&mut self) -> Result<String, ClientError> {
        self.responses.pop_front().ok_or(ClientError::Transport)
    }
    async fn close(&mut self) -> Result<(), ClientError> {
        Ok(())
    }
}

async fn session_round_trip<Q: WsRequest>(request: &Q, raw: Value) -> Q::Response {
    let sent = Arc::new(Mutex::new(Vec::new()));
    let socket = MockSocket {
        responses: VecDeque::from([
            json!({"trnm":"LOGIN","return_code":0}).to_string(),
            raw.to_string(),
        ]),
        sent: sent.clone(),
    };
    let mut session = WsSession::new(socket, SessionOptions::default()).unwrap();
    session
        .login(&Secret::new("synthetic-offline-token".into()))
        .await
        .unwrap();
    let response = session.call(request).await.unwrap();
    assert_eq!(
        sent.lock().unwrap()[1],
        serde_json::to_value(request).unwrap()
    );
    assert_eq!(response.raw, raw);
    assert!(response.acknowledged);
    response.typed
}

trait RowCoverage {
    fn assert_row_fields(&self);
}

macro_rules! row_coverage {
    ($($response:ident), *) => {
        $(
            impl RowCoverage for $response {
                fn assert_row_fields(&self) {
                    assert_eq!(self.data.as_ref().unwrap()[0].extra.len(), 1);
                }
            }
        )*
    }
}

row_coverage!(
    Ka10171Response,
    Ka10172Response,
    Ka10173Response,
    Usa20280Response,
    Usa20281Response,
    Usa20290Response
);

impl RowCoverage for Ka10174Response {
    fn assert_row_fields(&self) {}
}

impl RowCoverage for Usa20291Response {
    fn assert_row_fields(&self) {}
}

macro_rules! contract {
    ($test:ident, $req:ident, $decode:ident, $query:expr, $response:expr, $absent_ok:expr) => {
        // 조건검색 RPC의 원본 필드, 세션 왕복, 오류와 필수 입력 경계 검증
        #[tokio::test]
        async fn $test() {
            let wire: Value = $query;
            let request: $req = serde_json::from_value(wire.clone()).unwrap();
            assert_eq!(request.encode().unwrap(), wire);

            let raw: Value = $response;
            let frame = $decode(raw.clone()).unwrap();
            assert_eq!(frame.raw, raw);
            assert_eq!(serde_json::to_value(&frame.typed).unwrap(), raw);
            assert_eq!(frame.typed.extra.len(), 1);
            frame.typed.assert_row_fields();
            let session_response = session_round_trip(&request, raw.clone()).await;
            assert_eq!(serde_json::to_value(&session_response).unwrap(), raw);

            let mut failure = raw.clone();
            failure["return_code"] = json!(37);
            assert!(matches!(
                $decode(failure),
                Err(ClientError::Api {
                    return_code: 37,
                    detail_code: None
                })
            ));
            let mut mismatch = raw.clone();
            mismatch["trnm"] = json!("OTHER");
            assert!($decode(mismatch).is_err());
            assert_eq!($decode(json!({})).is_ok(), $absent_ok);

            // 연속조회 선택값을 제외한 필수 요청 필드가 누락되면 거부
            for field in wire.as_object().unwrap().keys() {
                if !matches!(field.as_str(), "cont_yn" | "next_key") {
                    let mut missing = wire.clone();
                    missing.as_object_mut().unwrap().remove(field);
                    assert!(
                        serde_json::from_value::<$req>(missing).is_err(),
                        "missing {field}"
                    );
                }
            }
        }
    };
}

contract!(
    mock_ka10171_contract,
    Ka10171Request,
    decode_ka10171,
    json!({"trnm":"CNSRLST"}),
    json!({"return_code":0,"return_msg":"","trnm":"CNSRLST","data":[{"seq":"001","name":"synthetic domestic condition","unknown_row":true}],"unknown":true}),
    true
);

contract!(
    mock_usa20280_contract,
    Usa20280Request,
    decode_usa20280,
    json!({"trnm":"GCNSRLST"}),
    json!({"return_code":0,"return_msg":"","trnm":"GCNSRLT","data":[{"seq":"002","name":"synthetic US condition","unknown_row":true}],"unknown":true}),
    true
);

contract!(
    mock_ka10172_contract,
    Ka10172Request,
    decode_ka10172,
    json!({"trnm":"CNSRREQ","seq":"001","search_type":"0","stex_tp":"K","cont_yn":"Y","next_key":"synthetic-cursor"}),
    json!({"return_code":0,"return_msg":"","trnm":"CNSRREQ","seq":"001","cont_yn":"Y","next_key":"next-synthetic","data":[{"9001":"A005930","302":"synthetic domestic security","10":"+00000100","25":"2","11":"+00000001","12":"00001500","13":"0000000001","16":"000000100","17":"000000101","18":"000000099","unknown_row":null}],"unknown":true}),
    true
);

contract!(
    mock_usa20281_contract,
    Usa20281Request,
    decode_usa20281,
    json!({"trnm":"GCNSRREQ","seq":"002","search_type":"0","cont_yn":"N"}),
    json!({"return_code":0,"return_msg":"","trnm":"GCNSRREQ","seq":"002","cont_yn":"N","next_key":"","data":[{"9001":"SYNTHETIC","302":"synthetic US security","10":"+00100.0000","25":"2","11":"+00001.0000","12":"+0001.50","13":"0000000001","16":"00100.0000","17":"00101.0000","18":"00099.0000","318":"synthetic industry","stex_tp":"ND","unknown_row":true}],"unknown":true}),
    true
);

contract!(
    mock_ka10173_contract,
    Ka10173Request,
    decode_ka10173,
    json!({"trnm":"CNSRREQ","seq":"001","search_type":"1","stex_tp":"A"}),
    json!({"return_code":0,"return_msg":"","trnm":"CNSRREQ","seq":"001","data":[{"jmcode":"A005930","unknown_row":true}],"unknown":true}),
    true
);

contract!(
    mock_usa20290_contract,
    Usa20290Request,
    decode_usa20290,
    json!({"trnm":"GCNSRREQ","seq":"002","search_type":"1"}),
    json!({"return_code":0,"return_msg":"","trnm":"GCNSRREQ","seq":"002","data":[{"jmcode":"SYNTHETIC","stexTp":"NY","unknown_row":true}],"unknown":true}),
    true
);

contract!(
    mock_ka10174_contract,
    Ka10174Request,
    decode_ka10174,
    json!({"trnm":"CNSRCLR","seq":"001"}),
    json!({"return_code":0,"return_msg":"","trnm":"CNSRCLR","seq":"001","unknown":true}),
    false
);

contract!(
    mock_usa20291_contract,
    Usa20291Request,
    decode_usa20291,
    json!({"trnm":"GCNSRCLR","seq":"002"}),
    json!({"return_code":0,"return_msg":"","trnm":"GCNSRCLR","seq":"002","unknown":true}),
    false
);

// 조건검색 입력과 연속조회 값을 명시된 형식에 따라 검증
#[test]
fn condition_request_validation_and_continuation_are_explicit() {
    let mut domestic = Ka10172Request {
        trnm: ConditionService::DomesticSearch,
        seq: "001".into(),
        search_type: "0".into(),
        stex_tp: "K".into(),
        cont_yn: None,
        next_key: None,
    };
    let mut us = Usa20281Request {
        trnm: ConditionService::UsSearch,
        seq: "002".into(),
        search_type: "0".into(),
        cont_yn: None,
        next_key: None,
    };
    assert_eq!(
        domestic.encode().unwrap(),
        json!({"trnm":"CNSRREQ","seq":"001","search_type":"0","stex_tp":"K"})
    );
    assert_eq!(
        us.encode().unwrap(),
        json!({"trnm":"GCNSRREQ","seq":"002","search_type":"0"})
    );
    domestic.cont_yn = Some("Y".into());
    us.cont_yn = Some("Y".into());
    assert!(domestic.encode().is_err());
    assert!(us.encode().is_err());
    domestic.next_key = Some(" ".into());
    us.next_key = Some("".into());
    assert!(domestic.encode().is_err());
    assert!(us.encode().is_err());
    domestic.next_key = Some("x".repeat(21));
    us.next_key = Some("x".repeat(21));
    assert!(domestic.encode().is_err());
    assert!(us.encode().is_err());
    domestic.next_key = Some("x".repeat(20));
    us.next_key = Some("x".repeat(20));
    assert!(domestic.encode().is_ok());
    assert!(us.encode().is_ok());
    domestic.cont_yn = Some("?".into());
    us.cont_yn = Some("?".into());
    assert!(domestic.encode().is_err());
    assert!(us.encode().is_err());
    domestic.cont_yn = None;
    us.cont_yn = None;
    domestic.seq = "0001".into();
    us.seq = "0001".into();
    assert!(domestic.encode().is_err());
    assert!(us.encode().is_err());
    domestic.seq = " ".into();
    us.seq = " ".into();
    assert!(domestic.encode().is_err());
    assert!(us.encode().is_err());
    domestic.seq = "001".into();
    us.seq = "002".into();
    domestic.search_type = "1".into();
    us.search_type = "1".into();
    assert!(domestic.encode().is_err());
    assert!(us.encode().is_err());
    domestic.search_type = "0".into();
    domestic.stex_tp = "N".into();
    assert!(domestic.encode().is_err());
    let realtime = Ka10173Request {
        trnm: ConditionService::DomesticSearch,
        seq: "001".into(),
        search_type: "1".into(),
        stex_tp: "K,A".into(),
    };
    assert!(realtime.encode().is_err());
    let realtime_us = Usa20290Request {
        trnm: ConditionService::UsSearch,
        seq: "002".into(),
        search_type: "0".into(),
    };
    assert!(realtime_us.encode().is_err());
    let clear = Ka10174Request {
        trnm: ConditionService::DomesticClear,
        seq: "".into(),
    };
    let clear_us = Usa20291Request {
        trnm: ConditionService::UsClear,
        seq: " ".into(),
    };
    assert!(clear.encode().is_err());
    assert!(clear_us.encode().is_err());
    assert!(
        Ka10171Request {
            trnm: ConditionService::UsList
        }
        .encode()
        .is_err()
    );
    assert!(
        Usa20280Request {
            trnm: ConditionService::DomesticList
        }
        .encode()
        .is_err()
    );
}

// 실시간 조건검색의 값과 미지 필드를 원형대로 보존
#[test]
fn condition_realtime_values_and_unknown_fields_are_preserved() {
    for exchange in ["K", "ND"] {
        let raw = json!({"trnm":"REAL","data":[{"type":"??","name":"synthetic condition result","values":{"841":"001","9001":"SYNTHETIC","843":"I","20":"120001","907":"2","9081":exchange,"unreviewed_fid":"  +0007 "},"unknown_item":true}],"unknown_frame":true});
        let frame = decode_condition_realtime(raw.clone())
            .unwrap_or_else(|error| panic!("{exchange} {error}"));
        assert_eq!(frame.raw, raw, "{exchange}");
        assert_eq!(
            serde_json::to_value(&frame.typed).unwrap(),
            raw,
            "{exchange}"
        );
        assert_eq!(frame.typed.data[0].values.extra.len(), 1, "{exchange}");
        let mut invalid = raw.clone();
        invalid["data"][0]["values"]["843"] = json!("?");
        assert!(decode_condition_realtime(invalid).is_err(), "{exchange}");
        let mut absent = raw;
        absent["data"][0]["values"]
            .as_object_mut()
            .unwrap()
            .remove("841");
        assert!(decode_condition_realtime(absent).is_err(), "{exchange}");
    }
}

// 미국 조건 목록 가이드의 요청 표와 응답 표에 서로 다르게 적힌 서비스명 모두 보존
#[test]
fn us_list_service_document_disagreement_is_retained() {
    for trnm in ["GCNSRLT", "GCNSRLST"] {
        let raw = json!({"return_code":0,"trnm":trnm});
        let frame = decode_usa20280(raw.clone()).unwrap_or_else(|error| panic!("{trnm} {error}"));
        assert_eq!(frame.typed.trnm.as_deref(), Some(trnm), "{trnm}");
        assert_eq!(frame.raw, raw, "{trnm}");
    }
}

// 선택 결과 코드가 없으면 성공으로 간주하지 않음
#[tokio::test]
async fn optional_result_code_does_not_fabricate_an_acknowledgement() {
    let raw = json!({"trnm":"GCNSRLST", "data":null, "unknown":"preserved"});
    let sent = Arc::new(Mutex::new(Vec::new()));
    let socket = MockSocket {
        responses: VecDeque::from([
            json!({"trnm":"LOGIN","return_code":0}).to_string(),
            raw.to_string(),
        ]),
        sent,
    };
    let mut session = WsSession::new(socket, SessionOptions::default()).unwrap();
    session
        .login(&Secret::new("synthetic-offline-token".into()))
        .await
        .unwrap();
    let response = session.call(&Usa20280Request::default()).await.unwrap();
    assert!(!response.acknowledged);
    assert!(response.typed.return_code.is_none());
    assert!(response.typed.data.is_none());
    assert_eq!(response.raw, raw);
    assert!(response.raw.get("data").unwrap().is_null());
}

// 2026-10-12 공개 HTML 필드 표에서 기대값 확인
// 각 필드를 구별할 수 있도록 직접 만든 문자열 사용
// URL 접두어: https://openapi.kiwoom.com/guide/apiGuideContents/
// 이름 매핑 오류를 잡기 위해 제품 코드의 필드 목록이나 공식 예제에서 값을 생성하지 않음
#[test]
fn condition_rows_have_independent_named_bindings() {
    macro_rules! named_row {
        ($decode:ident, $service:literal, {$($field:ident => $wire:literal),+ $(,)?}) => {{
            let raw = json!({"trnm":$service,"data":[{
                $($wire: concat!("synthetic-row-", $wire, ": +000.2500 "),)+
                "unknown_row": {"preserved":true}
            }]});
            let frame = $decode(raw.clone()).unwrap();
            let row = &frame.typed.data.as_ref().unwrap()[0];
            $(assert_eq!(row.$field.as_deref(), Some(concat!("synthetic-row-", $wire, ": +000.2500 ")),
                concat!(stringify!($field), " <- ", $wire));)+
            assert_eq!(row.extra.len(), 1);
            assert_eq!(row.extra["unknown_row"], json!({"preserved":true}));
            assert_eq!(frame.raw, raw);
        }};
    }
    named_row!(decode_ka10171, "CNSRLST", {seq => "seq", name => "name"});
    named_row!(decode_usa20280, "GCNSRLST", {seq => "seq", name => "name"});
    named_row!(decode_ka10172, "CNSRREQ", {
        instrument => "9001", name => "302", current_price => "10", change_sign => "25",
        change => "11", change_percent => "12", cumulative_volume => "13",
        open => "16", high => "17", low => "18"
    });
    named_row!(decode_usa20281, "GCNSRREQ", {
        instrument => "9001", name => "302", current_price => "10", change_sign => "25",
        change => "11", change_percent => "12", cumulative_volume => "13",
        open => "16", high => "17", low => "18", industry => "318", exchange => "stex_tp"
    });
    named_row!(decode_ka10173, "CNSRREQ", {jmcode => "jmcode"});
    named_row!(decode_usa20290, "GCNSRREQ", {jmcode => "jmcode", stex_tp => "stexTp"});
}

// ka10173/usa20290의 REAL 표에 공통으로 명시된 여섯 FID를 각각 이름으로 조회
// I/D는 문서의 선택값을 사용하고 나머지 문자열은 합성값 사용
// 실거래 의미로 변환하지 않음
#[test]
fn condition_notification_has_independent_named_bindings() {
    for change in ["I", "D"] {
        let raw = json!({"trnm":"REAL","data":[{
            "type":"??","name":"synthetic-notification-name",
            "values":{"841":"synthetic-sequence","9001":"synthetic-instrument",
                "843":change,"20":"synthetic-time","907":"synthetic-side",
                "9081":"synthetic-exchange","unknown_fid":"kept"}
        }]});
        let frame = decode_condition_realtime(raw.clone())
            .unwrap_or_else(|error| panic!("{change} {error}"));
        let item = &frame.typed.data[0];
        assert_eq!(item.api_type, "??", "{change}");
        assert_eq!(item.name, "synthetic-notification-name", "{change}");
        assert_eq!(item.values.seq, "synthetic-sequence", "{change}");
        assert_eq!(item.values.instrument, "synthetic-instrument", "{change}");
        assert_eq!(item.values.change, change, "{change}");
        assert_eq!(item.values.execution_time, "synthetic-time", "{change}");
        assert_eq!(item.values.sell_buy_type, "synthetic-side", "{change}");
        assert_eq!(item.values.exchange, "synthetic-exchange", "{change}");
        assert_eq!(item.values.extra["unknown_fid"], "kept", "{change}");
        assert_eq!(frame.raw, raw, "{change}");
    }
}

// API별 세션 메서드 여덟 개의 요청·응답 타입을 컴파일 시 확인
// MockSocket으로 실제 왕복 검증
// 전송 기대값은 요청을 재직렬화하지 않고 목록·일회검색·실시간검색·해제별로 직접 지정
#[tokio::test]
async fn named_condition_methods_send_typed_requests_and_return_wire_evidence() {
    let wires = [
        json!({"trnm":"CNSRLST"}),
        json!({"trnm":"CNSRREQ","seq":"101","search_type":"0","stex_tp":"K","cont_yn":"N"}),
        json!({"trnm":"CNSRREQ","seq":"102","search_type":"1","stex_tp":"A"}),
        json!({"trnm":"CNSRCLR","seq":"102"}),
        json!({"trnm":"GCNSRLST"}),
        json!({"trnm":"GCNSRREQ","seq":"201","search_type":"0","cont_yn":"Y","next_key":"synthetic-cursor"}),
        json!({"trnm":"GCNSRREQ","seq":"202","search_type":"1"}),
        json!({"trnm":"GCNSRCLR","seq":"202"}),
    ];
    let raw = [
        json!({"trnm":"CNSRLST","return_code":0,"data":[{"seq":"101","name":"synthetic domestic list"}],"future":"list-domestic"}),
        json!({"trnm":"CNSRREQ","return_code":0,"seq":"101","data":[{"9001":"A500001","10":"+00101100"}],"future":"once-domestic"}),
        json!({"trnm":"CNSRREQ","return_code":0,"seq":"102","data":[{"jmcode":"A500002"}],"future":"realtime-domestic"}),
        json!({"trnm":"CNSRCLR","return_code":0,"return_msg":"synthetic domestic cleared","seq":"102","future":"clear-domestic"}),
        json!({"trnm":"GCNSRLT","return_code":0,"data":[{"seq":"201","name":"synthetic US list"}],"future":"list-us"}),
        json!({"trnm":"GCNSRREQ","return_code":0,"seq":"201","data":[{"9001":"SYNTH1","318":"synthetic industry"}],"future":"once-us"}),
        json!({"trnm":"GCNSRREQ","return_code":0,"seq":"202","data":[{"jmcode":"SYNTH2","stexTp":"NY"}],"future":"realtime-us"}),
        json!({"trnm":"GCNSRCLR","return_code":0,"return_msg":"synthetic US cleared","seq":"202","future":"clear-us"}),
    ];
    let sent = Arc::new(Mutex::new(Vec::new()));
    let socket = MockSocket {
        responses: iter::once(json!({"trnm":"LOGIN","return_code":0}).to_string())
            .chain(raw.iter().map(Value::to_string))
            .collect(),
        sent: sent.clone(),
    };
    let mut session = WsSession::new(socket, SessionOptions::default()).unwrap();
    session
        .login(&Secret::new("synthetic-named-method-token".into()))
        .await
        .unwrap();

    macro_rules! reply_evidence {
        ($reply:ident, $index:literal) => {
            assert!($reply.acknowledged);
            assert_eq!($reply.raw, raw[$index]);
            assert_eq!($reply.typed.extra["future"], raw[$index]["future"]);
        };
    }
    let reply: WsReply<Ka10171Response> = session
        .ka10171(&serde_json::from_value::<Ka10171Request>(wires[0].clone()).unwrap())
        .await
        .unwrap();
    reply_evidence!(reply, 0);
    assert_eq!(
        reply.typed.data.unwrap()[0].name.as_deref(),
        Some("synthetic domestic list")
    );
    let reply: WsReply<Ka10172Response> = session
        .ka10172(&serde_json::from_value::<Ka10172Request>(wires[1].clone()).unwrap())
        .await
        .unwrap();
    reply_evidence!(reply, 1);
    assert_eq!(
        reply.typed.data.unwrap()[0].current_price.as_deref(),
        Some("+00101100")
    );
    let reply: WsReply<Ka10173Response> = session
        .ka10173(&serde_json::from_value::<Ka10173Request>(wires[2].clone()).unwrap())
        .await
        .unwrap();
    reply_evidence!(reply, 2);
    assert_eq!(
        reply.typed.data.unwrap()[0].jmcode.as_deref(),
        Some("A500002")
    );
    let reply: WsReply<Ka10174Response> = session
        .ka10174(&serde_json::from_value::<Ka10174Request>(wires[3].clone()).unwrap())
        .await
        .unwrap();
    reply_evidence!(reply, 3);
    assert_eq!(reply.typed.return_msg, "synthetic domestic cleared");
    assert_eq!(reply.typed.seq, "102");
    let reply: WsReply<Usa20280Response> = session
        .usa20280(&serde_json::from_value::<Usa20280Request>(wires[4].clone()).unwrap())
        .await
        .unwrap();
    reply_evidence!(reply, 4);
    assert_eq!(
        reply.typed.data.unwrap()[0].name.as_deref(),
        Some("synthetic US list")
    );
    let reply: WsReply<Usa20281Response> = session
        .usa20281(&serde_json::from_value::<Usa20281Request>(wires[5].clone()).unwrap())
        .await
        .unwrap();
    reply_evidence!(reply, 5);
    assert_eq!(
        reply.typed.data.unwrap()[0].industry.as_deref(),
        Some("synthetic industry")
    );
    let reply: WsReply<Usa20290Response> = session
        .usa20290(&serde_json::from_value::<Usa20290Request>(wires[6].clone()).unwrap())
        .await
        .unwrap();
    reply_evidence!(reply, 6);
    assert_eq!(reply.typed.data.unwrap()[0].stex_tp.as_deref(), Some("NY"));
    let reply: WsReply<Usa20291Response> = session
        .usa20291(&serde_json::from_value::<Usa20291Request>(wires[7].clone()).unwrap())
        .await
        .unwrap();
    reply_evidence!(reply, 7);
    assert_eq!(reply.typed.return_msg, "synthetic US cleared");
    assert_eq!(reply.typed.seq, "202");
    let sent = sent.lock().unwrap();
    assert_eq!(sent.len(), 9);
    assert_eq!(&sent[1..], wires.as_slice());
}
