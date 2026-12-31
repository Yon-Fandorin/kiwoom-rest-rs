//! 조건검색 RPC의 서비스 선택, 요청 검증과 세션 계약

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::responses::{
    Ka10171Response, Ka10172Response, Ka10173Response, Ka10174Response, Usa20280Response,
    Usa20281Response, Usa20290Response, Usa20291Response,
};
use crate::{
    ClientError,
    ws::{request::WsRequest, sealed::Sealed},
};

/// 타입이 정의된 조건검색 WebSocket 계약 ID 여덟 개
pub const CONTRACT_IDS: &[&str] = &[
    "ka10171", "ka10172", "ka10173", "ka10174", "usa20280", "usa20281", "usa20290", "usa20291",
];

/// 조건검색 RPC의 요청 서비스명
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[non_exhaustive]
pub enum ConditionService {
    /// 국내 조건 목록 조회
    #[serde(rename = "CNSRLST")]
    DomesticList,

    /// 국내 조건 검색
    #[serde(rename = "CNSRREQ")]
    DomesticSearch,

    /// 국내 조건 검색 해제
    #[serde(rename = "CNSRCLR")]
    DomesticClear,

    /// 미국 조건 목록 조회
    #[serde(rename = "GCNSRLST")]
    UsList,

    /// 미국 조건 검색
    #[serde(rename = "GCNSRREQ")]
    UsSearch,

    /// 미국 조건 검색 해제
    #[serde(rename = "GCNSRCLR")]
    UsClear,
}

fn service(actual: ConditionService, expected: ConditionService) -> Result<(), ClientError> {
    if actual != expected {
        return Err(ClientError::InvalidRequest(
            "wrong condition-search service",
        ));
    }
    Ok(())
}

const SEARCH_SEQ_MAX_BYTES: usize = 3;

fn nonempty(value: &str, max: usize) -> Result<(), ClientError> {
    if value.trim().is_empty() || (max != 0 && value.len() > max) {
        return Err(ClientError::InvalidRequest(
            "invalid condition-search field length",
        ));
    }
    Ok(())
}

fn selector(value: &str, choices: &[&str]) -> Result<(), ClientError> {
    if !choices.contains(&value) {
        return Err(ClientError::InvalidRequest(
            "unsupported condition-search selector",
        ));
    }
    Ok(())
}

// 정적 오류 문자열과 길이 검사에 같은 바이트 상한 사용
macro_rules! cursor_limit {
    ($max:literal) => {
        const MAX_CURSOR_BYTES: usize = $max;
        const CURSOR_TOO_LONG: &str = concat!("condition-search cursor exceeds ", $max);
    };
}

cursor_limit!(20);

fn continuation(yn: Option<&str>, key: Option<&str>) -> Result<(), ClientError> {
    if let Some(yn) = yn {
        selector(yn, &["Y", "N"])?;
    }
    let key = key.unwrap_or_default();
    if key.len() > MAX_CURSOR_BYTES {
        return Err(ClientError::InvalidRequest(CURSOR_TOO_LONG));
    }
    if yn == Some("Y") {
        nonempty(key, 0)?;
    }
    Ok(())
}

fn encode<T: Serialize>(request: &T) -> Result<Value, ClientError> {
    serde_json::to_value(request)
        .map_err(|_| ClientError::InvalidRequest("condition-search encoding failed"))
}

macro_rules! list_request {
    ($(#[$doc:meta])+ $name:ident, $expected:expr) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct $name {
            pub trnm: ConditionService,
        }

        impl Default for $name {
            fn default() -> Self {
                Self { trnm: $expected }
            }
        }

        impl $name {
            /// 조건 목록 조회 서비스명 검사
            ///
            /// # Errors
            ///
            /// 해당 시장의 조건 목록 조회 서비스와 `trnm`이 다르면 거부
            pub fn validate(&self) -> Result<(), ClientError> {
                service(self.trnm, $expected)
            }

            /// 요청 검증 후 원본 필드명으로 JSON 생성
            ///
            /// # Errors
            ///
            /// [규칙 검사](Self::validate)에 실패하거나 요청을 JSON으로 직렬화할 수 없으면 오류 반환
            pub fn encode(&self) -> Result<Value, ClientError> {
                self.validate()?;
                encode(self)
            }
        }
    };
}

list_request!(
    /// [`ka10171`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10171) 국내 조건검색 목록 요청
    Ka10171Request,
    ConditionService::DomesticList
);

list_request!(
    /// [`usa20280`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20280) 미국 조건검색 목록 요청
    Usa20280Request,
    ConditionService::UsList
);

/// [`ka10172`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10172) 국내 일회성 조건검색 요청
///
/// 연속 조회 조건 생략 가능
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10172Request {
    pub trnm: ConditionService,

    /// 비어 있지 않은 조건 순번: 최대 3바이트
    pub seq: String,

    /// 검색 구분: 0
    pub search_type: String,

    /// 국내 거래소 선택값 K/A
    pub stex_tp: String,

    /// 연속조회 선택값 Y/N
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cont_yn: Option<String>,

    /// 연속조회 커서
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_key: Option<String>,
}

impl Ka10172Request {
    /// 서비스명과 조건 순번, 검색 구분, 거래소, 연속조회 조건 검사
    ///
    /// # Errors
    ///
    /// - `trnm`이 `CNSRREQ`가 아니거나 조건 순번이 비었거나 공백뿐이거나 3바이트를 넘으면 거부
    /// - 검색 구분이 0이 아니거나 거래소가 K·A 이외의 값이면 거부
    /// - 지정한 `cont_yn`이 Y·N 이외의 값이거나 커서가 20바이트를 넘으면 거부
    /// - Y일 때 커서가 없거나 비었거나 공백뿐이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        service(self.trnm, ConditionService::DomesticSearch)?;
        nonempty(&self.seq, SEARCH_SEQ_MAX_BYTES)?;
        selector(&self.search_type, &["0"])?;
        selector(&self.stex_tp, &["K", "A"])?;
        continuation(self.cont_yn.as_deref(), self.next_key.as_deref())
    }

    /// 요청 검증 후 원본 필드명으로 JSON 생성
    ///
    /// # Errors
    ///
    /// [규칙 검사](Self::validate)에 실패하거나 요청을 JSON으로 직렬화할 수 없으면 오류 반환
    pub fn encode(&self) -> Result<Value, ClientError> {
        self.validate()?;
        encode(self)
    }
}

/// [`usa20281`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20281) 미국 일회성 조건검색 요청
///
/// 연속 조회 조건 생략 가능
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa20281Request {
    pub trnm: ConditionService,

    /// 비어 있지 않은 조건 순번: 최대 3바이트
    pub seq: String,

    /// 검색 구분: 0
    pub search_type: String,

    /// 연속조회 선택값 Y/N
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cont_yn: Option<String>,

    /// 연속조회 커서
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_key: Option<String>,
}

impl Usa20281Request {
    /// 서비스명과 조건 순번, 검색 구분, 연속조회 조건 검사
    ///
    /// # Errors
    ///
    /// - `trnm`이 `GCNSRREQ`가 아니거나 조건 순번이 비었거나 공백뿐이거나 3바이트를 넘으면 거부
    /// - 검색 구분이 0이 아니면 거부
    /// - 지정한 `cont_yn`이 Y·N 이외의 값이거나 커서가 20바이트를 넘으면 거부
    /// - Y일 때 커서가 없거나 비었거나 공백뿐이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        service(self.trnm, ConditionService::UsSearch)?;
        nonempty(&self.seq, SEARCH_SEQ_MAX_BYTES)?;
        selector(&self.search_type, &["0"])?;
        continuation(self.cont_yn.as_deref(), self.next_key.as_deref())
    }

    /// 요청 검증 후 원본 필드명으로 JSON 생성
    ///
    /// # Errors
    ///
    /// [규칙 검사](Self::validate)에 실패하거나 요청을 JSON으로 직렬화할 수 없으면 오류 반환
    pub fn encode(&self) -> Result<Value, ClientError> {
        self.validate()?;
        encode(self)
    }
}

/// [`ka10173`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10173) 국내 실시간 조건검색 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10173Request {
    pub trnm: ConditionService,

    /// 비어 있지 않은 조건 순번: 최대 3바이트
    pub seq: String,

    /// 검색 구분: 1
    pub search_type: String,

    /// 국내 거래소 선택값 K/A
    pub stex_tp: String,
}

impl Ka10173Request {
    /// 서비스명과 조건 순번, 검색 구분, 거래소 검사
    ///
    /// # Errors
    ///
    /// - `trnm`이 `CNSRREQ`가 아니거나 조건 순번이 비었거나 공백뿐이거나 3바이트를 넘으면 거부
    /// - 검색 구분이 1이 아니거나 거래소가 K·A 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        service(self.trnm, ConditionService::DomesticSearch)?;
        nonempty(&self.seq, SEARCH_SEQ_MAX_BYTES)?;
        selector(&self.search_type, &["1"])?;
        selector(&self.stex_tp, &["K", "A"])
    }

    /// 요청 검증 후 원본 필드명으로 JSON 생성
    ///
    /// # Errors
    ///
    /// [규칙 검사](Self::validate)에 실패하거나 요청을 JSON으로 직렬화할 수 없으면 오류 반환
    pub fn encode(&self) -> Result<Value, ClientError> {
        self.validate()?;
        encode(self)
    }
}

/// [`usa20290`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20290) 미국 실시간 조건검색 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa20290Request {
    pub trnm: ConditionService,

    /// 비어 있지 않은 조건 순번: 최대 3바이트
    pub seq: String,

    /// 검색 구분: 1
    pub search_type: String,
}

impl Usa20290Request {
    /// 서비스명과 조건 순번, 검색 구분 검사
    ///
    /// # Errors
    ///
    /// - `trnm`이 `GCNSRREQ`가 아니거나 조건 순번이 비었거나 공백뿐이거나 3바이트를 넘으면 거부
    /// - 검색 구분이 1이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        service(self.trnm, ConditionService::UsSearch)?;
        nonempty(&self.seq, SEARCH_SEQ_MAX_BYTES)?;
        selector(&self.search_type, &["1"])
    }

    /// 요청 검증 후 원본 필드명으로 JSON 생성
    ///
    /// # Errors
    ///
    /// [규칙 검사](Self::validate)에 실패하거나 요청을 JSON으로 직렬화할 수 없으면 오류 반환
    pub fn encode(&self) -> Result<Value, ClientError> {
        self.validate()?;
        encode(self)
    }
}

macro_rules! clear_request {
    ($(#[$doc:meta])+ $name:ident, $expected:expr) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Serialize, Deserialize)]
        pub struct $name {
            pub trnm: ConditionService,

            /// 조건 순번
            pub seq: String,
        }

        impl $name {
            /// 해제 서비스명이 맞는지, 조건 순번이 비었거나 공백뿐인지 검사
            ///
            /// # Errors
            ///
            /// 해당 시장의 해제 서비스가 아니거나 조건 순번이 비었거나 공백뿐이면 거부
            pub fn validate(&self) -> Result<(), ClientError> {
                service(self.trnm, $expected)?;
                nonempty(&self.seq, 0)
            }

            /// 요청 검증 후 원본 필드명으로 JSON 생성
            ///
            /// # Errors
            ///
            /// [규칙 검사](Self::validate)에 실패하거나 요청을 JSON으로 직렬화할 수 없으면 오류 반환
            pub fn encode(&self) -> Result<Value, ClientError> {
                self.validate()?;
                encode(self)
            }
        }
    };
}

clear_request!(
    /// [`ka10174`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10174) 국내 실시간 조건검색 해제 요청
    Ka10174Request,
    ConditionService::DomesticClear
);

clear_request!(
    /// [`usa20291`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20291) 미국 실시간 조건검색 해제 요청
    Usa20291Request,
    ConditionService::UsClear
);

macro_rules! session_contract {
    ($req:ident, $res:ident, $id:literal, $services:expr) => {
        impl Sealed for $req {}

        impl WsRequest for $req {
            type Response = $res;

            fn api_id(&self) -> &'static str {
                $id
            }

            fn expected_services(&self) -> &'static [&'static str] {
                $services
            }

            fn validate(&self) -> Result<(), ClientError> {
                $req::validate(self)
            }
        }
    };
}

session_contract!(Ka10171Request, Ka10171Response, "ka10171", &["CNSRLST"]);

session_contract!(Ka10172Request, Ka10172Response, "ka10172", &["CNSRREQ"]);

session_contract!(Ka10173Request, Ka10173Response, "ka10173", &["CNSRREQ"]);

session_contract!(Ka10174Request, Ka10174Response, "ka10174", &["CNSRCLR"]);

session_contract!(
    Usa20280Request,
    Usa20280Response,
    "usa20280",
    &["GCNSRLST", "GCNSRLT"]
);

session_contract!(Usa20281Request, Usa20281Response, "usa20281", &["GCNSRREQ"]);

session_contract!(Usa20290Request, Usa20290Response, "usa20290", &["GCNSRREQ"]);

session_contract!(Usa20291Request, Usa20291Response, "usa20291", &["GCNSRCLR"]);
