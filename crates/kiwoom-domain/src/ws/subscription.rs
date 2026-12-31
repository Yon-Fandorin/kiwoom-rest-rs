//! 등록·해제 요청의 항목 형식과 그룹 검증
//! 세션과 복구 계층에서 사용할 수 있는 요청 메타데이터와 확인 응답

mod group;

pub use group::{
    RealtimeSubscription, RefreshMode, RegistrationAcknowledgement, SubscriptionAction,
};
use serde::Serialize;

use super::{
    limits::{
        DOMESTIC_ITEM_MAX_BYTES, ELW_CODE_BYTES, INDUSTRY_CODE_BYTES, INVALID_ELW, INVALID_INDUSTRY,
    },
    realtime::RealtimeType,
};
use crate::{ClientError, common::UsExchange};

const SHORT_ITEM_MAX_BYTES: usize = 100;

/// 미국 등록 요청에 쓰는 종목 코드와 거래소 객체
/// 입력한 종목 코드를 그대로 보존하고 `stex_tp`에는 [`UsExchange`]의 거래소 코드 사용
///
/// * [`FE`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FE) 미국 주식 체결가
/// * [`FT`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FT) 미국 주식 10단계 호가
#[derive(Debug, Clone, Serialize)]
pub struct UsInstrument {
    jmcode: String,
    stex_tp: UsExchange,
}

impl UsInstrument {
    /// 종목 코드와 거래소로 미국 종목 객체 생성
    ///
    /// # Errors
    ///
    /// 종목 코드가 비었거나 공백뿐이거나 제어 문자를 포함하면 거부
    pub fn new(ticker: &str, exchange: UsExchange) -> Result<Self, ClientError> {
        if ticker.trim().is_empty() || ticker.chars().any(char::is_control) {
            return Err(ClientError::InvalidRequest("invalid realtime ticker"));
        }
        Ok(Self {
            jmcode: ticker.into(),
            stex_tp: exchange,
        })
    }
}

#[derive(Debug, Clone, Serialize)]
#[serde(untagged)]
enum RegistrationElements {
    Strings([String; 1]),
    Us(Vec<UsInstrument>),
}

/// 피드별로 형식을 검증한 항목과 단일 피드 ID를 묶은 등록 항목
///
/// * [`00`](https://openapi.kiwoom.com/guide/apiGuideContents/14/00) 국내 주문·체결
/// * [`04`](https://openapi.kiwoom.com/guide/apiGuideContents/14/04) 국내 잔고
/// * [`0A`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0A) 주식 기세
/// * [`0B`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0B) 주식 체결
/// * [`0C`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0C) 주식 우선호가
/// * [`0D`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0D) 주식 호가 잔량
/// * [`0E`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0E) 주식 시간외 호가
/// * [`0F`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0F) 당일 주식 거래원
/// * [`0G`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0G) ETF 순자산가치
/// * [`0H`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0H) 주식 예상 체결
/// * [`0I`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0I) 국제 금 환산 가격
/// * [`0J`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0J) 업종 지수
/// * [`0U`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0U) 업종 등락
/// * [`0g`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0g) 주식 종목 정보
/// * [`0m`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0m) ELW 이론가
/// * [`0s`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0s) 장 시작 시간
/// * [`0u`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0u) ELW 지표
/// * [`0w`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0w) 종목별 프로그램 매매
/// * [`1h`](https://openapi.kiwoom.com/guide/apiGuideContents/14/1h) 변동성 완화장치 발동·해제
/// * [`F4`](https://openapi.kiwoom.com/guide/apiGuideContents/40/F4) 미국 주식 주문 확인
/// * [`F5`](https://openapi.kiwoom.com/guide/apiGuideContents/40/F5) 미국 주식 체결
/// * [`FE`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FE) 미국 주식 체결가
/// * [`FT`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FT) 미국 주식 10단계 호가
#[derive(Debug, Clone, Serialize)]
pub struct SubscriptionEntry {
    #[serde(skip_serializing_if = "Option::is_none")]
    item: Option<RegistrationElements>,
    #[serde(rename = "type")]
    types: Vec<RealtimeType>,
}

impl SubscriptionEntry {
    /// 국내 피드의 `item`은 표에 `String`으로 기재되어 있으나 요청 예시에 따라 단일 원소 배열 사용
    /// 여러 종목은 `data`에 나눠 지정하고 `None`이면 `item` 필드 생략
    ///
    /// # Errors
    ///
    /// - 미국 피드나 국내 `00`·`0s`·`1h`를 지정하거나 입력한 값이 비었거나 공백뿐이거나 제어 문자를
    ///   포함하면 거부
    /// - `0g`·`0u`는 100바이트, 나머지는 200바이트를 넘으면 거부
    /// - `0m`·`0u`는 ASCII 영숫자 6자, `0J`는 ASCII 숫자 3자리, `0I`는 `MGD`·`MGU` 이외의 값이면
    ///   거부
    pub fn domestic(api: RealtimeType, item: Option<&str>) -> Result<Self, ClientError> {
        if matches!(
            api,
            RealtimeType::DomesticOrder
                | RealtimeType::MarketTime
                | RealtimeType::VolatilityInterruption
                | RealtimeType::UsOrderConfirmation
                | RealtimeType::UsExecution
                | RealtimeType::UsTradePrice
                | RealtimeType::UsOrderBook
        ) {
            return Err(ClientError::InvalidRequest(
                "realtime type requires a different item shape",
            ));
        }
        if let Some(v) = item {
            let max = if matches!(
                api,
                RealtimeType::StockInformation | RealtimeType::ElwIndicator
            ) {
                SHORT_ITEM_MAX_BYTES
            } else {
                DOMESTIC_ITEM_MAX_BYTES
            };
            if v.trim().is_empty() || v.len() > max || v.chars().any(char::is_control) {
                return Err(ClientError::InvalidRequest("invalid realtime item"));
            }
            if matches!(
                api,
                RealtimeType::ElwTheoretical | RealtimeType::ElwIndicator
            ) && (v.len() != ELW_CODE_BYTES || !v.bytes().all(|b| b.is_ascii_alphanumeric()))
            {
                return Err(ClientError::InvalidRequest(INVALID_ELW));
            }
            if api == RealtimeType::IndustryIndex
                && (v.len() != INDUSTRY_CODE_BYTES || !v.bytes().all(|b| b.is_ascii_digit()))
            {
                return Err(ClientError::InvalidRequest(INVALID_INDUSTRY));
            }
            if api == RealtimeType::InternationalGold && !["MGD", "MGU"].contains(&v) {
                return Err(ClientError::InvalidRequest("undocumented gold item"));
            }
        }
        Ok(Self {
            item: item.map(|v| RegistrationElements::Strings([v.into()])),
            types: vec![api],
        })
    }

    /// 국내 00·04·0s·1h의 요청 예시와 미국 F4·F5의 설명에 따른 `"item":[""]` 형식
    /// `04`는 전체 종목 지정 방식이 예시에만 있고 `F4`·`F5`는 표와 예시의 객체 배열이 설명과 불일치
    /// `F4`·`F5`에서 서버가 허용하는 형식은 미확인
    ///
    /// # Errors
    ///
    /// 피드 ID가 `00`·`04`·`0s`·`1h`·`F4`·`F5` 중 하나가 아니면 거부
    pub fn all_instruments(api: RealtimeType) -> Result<Self, ClientError> {
        if !matches!(
            api,
            RealtimeType::DomesticOrder
                | RealtimeType::DomesticBalance
                | RealtimeType::MarketTime
                | RealtimeType::VolatilityInterruption
                | RealtimeType::UsOrderConfirmation
                | RealtimeType::UsExecution
        ) {
            return Err(ClientError::InvalidRequest(
                "realtime type has no verified all-instrument shape",
            ));
        }
        Ok(Self {
            item: Some(RegistrationElements::Strings([String::new()])),
            types: vec![api],
        })
    }

    /// FE·FT 피드용으로 비어 있지 않은 미국 종목 객체 배열 구성
    ///
    /// # Errors
    ///
    /// 피드 ID가 `FE`나 `FT`가 아니거나 종목 목록이 비어 있으면 거부
    pub fn us_market(api: RealtimeType, items: Vec<UsInstrument>) -> Result<Self, ClientError> {
        if !matches!(api, RealtimeType::UsTradePrice | RealtimeType::UsOrderBook)
            || items.is_empty()
        {
            return Err(ClientError::InvalidRequest(
                "invalid US realtime item shape",
            ));
        }
        Ok(Self {
            item: Some(RegistrationElements::Us(items)),
            types: vec![api],
        })
    }
}
