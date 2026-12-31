//! 조건검색 REAL 알림의 필수 FID와 선택값 검증

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::responses::{ConditionFrame, decode};
use crate::ClientError;

/// 국내·미국 조건 검색 페이지에 공통으로 명시된 REAL 값
/// 가격·수량·거래 의미를 추론하지 않고 원본 문자열 보존
///
/// * [`ka10173`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10173) 국내 실시간 조건검색
/// * [`usa20290`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20290) 미국 실시간
///   조건검색
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConditionRealtimeValues {
    /// 조건 순번: FID 841
    #[serde(rename = "841")]
    pub seq: String,

    /// 종목 코드: FID 9001
    #[serde(rename = "9001")]
    pub instrument: String,

    /// 편입 I 또는 이탈 D: FID 843
    #[serde(rename = "843")]
    pub change: String,

    /// 원본 체결 시간: FID 20
    #[serde(rename = "20")]
    pub execution_time: String,

    /// 원본 매도·매수 구분: FID 907
    #[serde(rename = "907")]
    pub sell_buy_type: String,

    /// 원본 거래소 구분: FID 9081
    #[serde(rename = "9081")]
    pub exchange: String,

    /// 알 수 없는 원본 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 조건검색 REAL 알림의 개별 항목
///
/// * [`ka10173`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10173) 국내 실시간 조건검색
/// * [`usa20290`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20290) 미국 실시간
///   조건검색
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConditionRealtimeItem {
    /// 가이드에 일반 TR 예시만 있어 전용 피드 ID를 가정하지 않고 2바이트 길이만 검사
    #[serde(rename = "type")]
    pub api_type: String,

    /// 원본 실시간 항목명
    pub name: String,

    /// 필수 FID 값
    pub values: ConditionRealtimeValues,

    /// 알 수 없는 원본 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// 조건검색 REAL 알림의 전체 응답
///
/// * [`ka10173`](https://openapi.kiwoom.com/guide/apiGuideContents/15/ka10173) 국내 실시간 조건검색
/// * [`usa20290`](https://openapi.kiwoom.com/guide/apiGuideContents/39/usa20290) 미국 실시간
///   조건검색
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct ConditionRealtimeResponse {
    /// 원본 서비스명 REAL
    pub trnm: String,

    /// 조건검색 알림 항목
    pub data: Vec<ConditionRealtimeItem>,

    /// 알 수 없는 원본 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

/// REAL 서비스와 필수 FID를 디코딩한 뒤 타입의 바이트 길이와 I/D 선택값 검사
/// 원본 JSON 보존
/// 특정 실시간 타입이나 구독 등록 여부는 추론하지 않음
///
/// # Errors
///
/// - 서비스명이 `REAL`이 아니거나 반환된 `return_code`가 정수 0이 아니거나 필수 FID 등 응답 형식이
///   맞지 않으면 거부
/// - 항목의 `type`이 2바이트가 아니거나 편입·이탈 코드가 `I`나 `D`가 아니어도 거부
pub fn decode_condition_realtime(
    raw: Value,
) -> Result<ConditionFrame<ConditionRealtimeResponse>, ClientError> {
    let frame: ConditionFrame<ConditionRealtimeResponse> = decode(raw, &["REAL"])?;
    for item in &frame.typed.data {
        if item.api_type.len() != 2 || !matches!(item.values.change.as_str(), "I" | "D") {
            return Err(ClientError::Protocol(
                "invalid documented condition realtime selector",
            ));
        }
    }
    Ok(frame)
}
