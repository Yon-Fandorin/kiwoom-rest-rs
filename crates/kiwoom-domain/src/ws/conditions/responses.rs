//! 조건검색 RPC의 응답 계약과 서비스별 디코딩

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_json::Value;

use crate::ClientError;

macro_rules! row {
    ($(#[$doc:meta])+ $name:ident { $($field:ident => $wire:literal),* $(,)? }) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            $(
                #[doc = concat!("원본 필드 `", $wire, "`의 선택적 문자열 값")]
                #[serde(rename = $wire, default, skip_serializing_if = "Option::is_none")]
                pub $field: Option<String>,

            )*

            /// 알 수 없는 원본 필드
            #[serde(flatten)]
            pub extra: BTreeMap<String, Value>,
        }
    }
}

row!(
    /// [`ka10171`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10171) 국내 조건검색 목록 응답 행
    Ka10171Row {
        seq => "seq",
        name => "name"
    }
);

row!(
    /// [`usa20280`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20280) 미국 조건검색 목록 응답 행
    Usa20280Row {
        seq => "seq",
        name => "name"
    }
);

row!(
    /// [`ka10172`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10172) 국내 일회성 조건검색 응답 행
    Ka10172Row {
        instrument => "9001",
        name => "302",
        current_price => "10",
        change_sign => "25",
        change => "11",
        change_percent => "12",
        cumulative_volume => "13",
        open => "16",
        high => "17",
        low => "18"
    }
);

row!(
    /// [`usa20281`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20281) 미국 일회성 조건검색 응답 행
    Usa20281Row {
        instrument => "9001",
        name => "302",
        current_price => "10",
        change_sign => "25",
        change => "11",
        change_percent => "12",
        cumulative_volume => "13",
        open => "16",
        high => "17",
        low => "18",
        industry => "318",
        exchange => "stex_tp"
    }
);

row!(
    /// [`ka10173`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10173) 국내 실시간 조건검색 응답 행
    Ka10173Row {
        jmcode => "jmcode"
    }
);

row!(
    /// [`usa20290`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20290) 미국 실시간 조건검색 응답 행
    Usa20290Row {
        jmcode => "jmcode",
        stex_tp => "stexTp"
    }
);

macro_rules! response {
    ($(#[$doc:meta])+ $name:ident, $row:ident; $($field:ident),* $(,)?) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Default, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            /// 원본 결과 코드
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub return_code: Option<i64>,

            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub return_msg: Option<String>,

            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub trnm: Option<String>,

            $(
                #[doc = concat!("선택적 원본 필드 `", stringify!($field), "`")]
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub $field: Option<String>,

            )*

            /// 조건검색 결과 행
            #[serde(default, skip_serializing_if = "Option::is_none")]
            pub data: Option<Vec<$row>>,

            /// 알 수 없는 원본 필드
            #[serde(flatten)]
            pub extra: BTreeMap<String, Value>,
        }
    }
}

response!(
    /// [`ka10171`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10171) 국내 조건검색 목록 응답
    Ka10171Response, Ka10171Row;
);

response!(
    /// [`usa20280`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20280) 미국 조건검색 목록 응답
    Usa20280Response, Usa20280Row;
);

response!(
    /// [`ka10172`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10172) 국내 일회성 조건검색 응답
    Ka10172Response, Ka10172Row; seq, cont_yn, next_key
);

response!(
    /// [`usa20281`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20281) 미국 일회성 조건검색 응답
    Usa20281Response, Usa20281Row; seq, cont_yn, next_key
);

response!(
    /// [`ka10173`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10173) 국내 실시간 조건검색 응답
    Ka10173Response, Ka10173Row; seq
);

response!(
    /// [`usa20290`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20290) 미국 실시간 조건검색 응답
    Usa20290Response, Usa20290Row; seq
);

macro_rules! clear_response {
    ($(#[$doc:meta])+ $name:ident) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Serialize, Deserialize)]
        #[non_exhaustive]
        pub struct $name {
            /// 원본 결과 코드
            pub return_code: i64,

            pub return_msg: String,

            pub trnm: String,

            /// 조건 순번
            pub seq: String,

            /// 알 수 없는 원본 필드
            #[serde(flatten)]
            pub extra: BTreeMap<String, Value>,
        }
    };
}

clear_response!(
    /// [`ka10174`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10174) 국내 실시간 조건검색 해제 응답
    Ka10174Response
);

clear_response!(
    /// [`usa20291`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20291) 미국 실시간 조건검색 해제 응답
    Usa20291Response
);

/// 조건검색 응답의 해석 결과와 원본 JSON
///
/// 목록·검색 응답은 `return_code`나 `trnm`이 없어도 디코딩할 수 있으나 구독 성공으로 간주하지 않음
/// 해제 응답(`ka10174`·`usa20291`)은 `return_code`·`return_msg`·`trnm`·`seq` 중 하나라도 빠지면
/// 디코딩 실패
///
/// * [`ka10171`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10171) 국내 조건검색 목록
/// * [`ka10172`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10172) 국내 일회성 조건검색
/// * [`ka10173`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10173) 국내 실시간 조건검색
/// * [`ka10174`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10174) 국내 실시간 조건검색
///   해제
/// * [`usa20280`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20280) 미국 조건검색 목록
/// * [`usa20281`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20281) 미국 일회성
///   조건검색
/// * [`usa20290`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20290) 미국 실시간
///   조건검색
/// * [`usa20291`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20291) 미국 실시간
///   조건검색 해제
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ConditionFrame<T> {
    /// 타입으로 해석한 응답
    pub typed: T,

    /// 전체 원본 JSON
    pub raw: Value,
}

// RPC와 REAL 알림에 같은 결과 코드·서비스명 검사 규칙과 원본 보존 규칙 적용
pub fn decode<T: DeserializeOwned>(
    raw: Value,
    services: &[&str],
) -> Result<ConditionFrame<T>, ClientError> {
    if let Some(code) = raw.get("return_code") {
        let code = code
            .as_i64()
            .ok_or(ClientError::Protocol("invalid condition result code"))?;
        if code != 0 {
            return Err(ClientError::api(code, raw["return_msg"].as_str()));
        }
    }
    if let Some(trnm) = raw.get("trnm") {
        let trnm = trnm
            .as_str()
            .ok_or(ClientError::Protocol("invalid condition service"))?;
        if !services.contains(&trnm) {
            return Err(ClientError::Protocol("condition service mismatch"));
        }
    }
    let typed = serde_json::from_value(raw.clone())
        .map_err(|_| ClientError::Protocol("invalid condition response"))?;
    Ok(ConditionFrame { typed, raw })
}

macro_rules! decoder {
    ($method:ident, $res:ident, $services:expr) => {
        #[doc = concat!(stringify!($res), " 디코딩 시 원본 JSON과 선택 필드의 생략 여부 보존")]
        ///
        /// # Errors
        ///
        /// - 반환된 `return_code`가 정수 0이 아니거나 `trnm`이 이 요청의 응답 서비스와 다르면 거부
        /// - 필수 필드 누락 등으로 응답 타입을 해석할 수 없어도 거부
        pub fn $method(raw: Value) -> Result<ConditionFrame<$res>, ClientError> {
            decode(raw, $services)
        }
    };
}

decoder!(decode_ka10171, Ka10171Response, &["CNSRLST"]);

// 공개 표에서 usa20280의 요청과 응답에 서로 다른 서비스명 기재
// 두 표기 모두 허용
// 실제 서버가 어느 표기를 쓰는지는 단정하지 않음
decoder!(decode_usa20280, Usa20280Response, &["GCNSRLST", "GCNSRLT"]);

decoder!(decode_ka10172, Ka10172Response, &["CNSRREQ"]);

decoder!(decode_usa20281, Usa20281Response, &["GCNSRREQ"]);

decoder!(decode_ka10173, Ka10173Response, &["CNSRREQ"]);

decoder!(decode_usa20290, Usa20290Response, &["GCNSRREQ"]);

decoder!(decode_ka10174, Ka10174Response, &["CNSRCLR"]);

decoder!(decode_usa20291, Usa20291Response, &["GCNSRCLR"]);
