//! 피드 식별자와 FID 값 계약의 대응, 피드별 디코딩
//! 알려진 FID의 원문 문자열과 아직 계약에 없는 FID 보존

#[macro_use]
mod macros;

mod domestic;
mod us;

pub use domestic::{
    AfterHoursQuoteValues, BestQuoteValues, DomesticBalanceValues, DomesticOrderBookValues,
    DomesticOrderValues, ElwIndicatorValues, ElwTheoreticalValues, EtfNavValues,
    ExpectedExecutionValues, IndustryChangeValues, IndustryIndexValues, InternationalGoldValues,
    MarketTimeValues, ProgramTradingValues, StockBrokerValues, StockExecutionValues,
    StockInformationValues, StockQuoteValues, VolatilityInterruptionValues,
};
use serde::{Deserialize, Serialize};
use serde_json::Value;
pub use us::{UsExecutionValues, UsOrderBookValues, UsOrderConfirmationValues, UsTradePriceValues};

use crate::ClientError;

macro_rules! payloads {
    ($(($variant:ident,$id:literal,$values:ident)),+ $(,)?) => {
        /// 타입이 정의된 실시간 피드 ID 목록
        /// 등록 요청을 검증할 때도 사용
        pub const CONTRACT_IDS: &[&str] = &[$($id),+];

        /// 등록 요청과 페이로드 디코딩에 사용하는 공개 피드 식별자
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
        #[non_exhaustive]
        pub enum RealtimeType {
            $(
                #[doc = concat!("공개 실시간 피드 `", $id, "`")]
                #[serde(rename = $id)]
                $variant

            ),+
        }

        impl RealtimeType {
            /// 증권사 요청·응답의 대소문자를 그대로 유지한 피드 ID
            pub const fn api_id(self) -> &'static str {
                match self {
                    $(Self::$variant => $id),+
                }
            }
        }

        /// 피드 ID로 선택한 FID 계약과 알 수 없는 피드의 원문 값
        #[derive(Debug, Clone)]
        #[non_exhaustive]
        pub enum RealtimePayload {
            $(
                #[doc = concat!("피드 `", $id, "`의 값에서 각 FID의 원문과 알 수 없는 FID 보존")]
                $variant(Box<$values>),

            )+
            /// 타입이 정의되지 않았거나 ID가 없는 피드
            /// 값의 JSON 형식은 제한하지 않음
            #[non_exhaustive]
            Unknown {
                /// 전달받은 피드 ID
                /// 누락 시 `None`
                api_id: Option<String>,

                /// 타입 변환 없이 보존한 페이로드 JSON 값
                values: Value,
            },
        }

        // 프레임 모듈에서 피드별 매핑을 몰라도 되도록 여기서 FID 계약 선택
        pub fn decode_payload(id: Option<&str>, value: Value) -> Result<RealtimePayload, ClientError> {
            match id {
                $(Some($id) => {
                    if !value.is_object() {
                        return Err(ClientError::Protocol("invalid realtime FID object"));
                    }
                    serde_json::from_value::<$values>(value)
                        .map(|v| RealtimePayload::$variant(Box::new(v)))
                        .map_err(|_| ClientError::Protocol("invalid realtime FID object"))
                },)+
                _ => Ok(RealtimePayload::Unknown { api_id: id.map(str::to_owned), values: value }),
            }
        }
    };
}

payloads!(
    (DomesticOrder, "00", DomesticOrderValues),
    (DomesticBalance, "04", DomesticBalanceValues),
    (StockQuote, "0A", StockQuoteValues),
    (StockExecution, "0B", StockExecutionValues),
    (BestQuote, "0C", BestQuoteValues),
    (DomesticOrderBook, "0D", DomesticOrderBookValues),
    (AfterHoursQuote, "0E", AfterHoursQuoteValues),
    (StockBroker, "0F", StockBrokerValues),
    (EtfNav, "0G", EtfNavValues),
    (ExpectedExecution, "0H", ExpectedExecutionValues),
    (InternationalGold, "0I", InternationalGoldValues),
    (IndustryIndex, "0J", IndustryIndexValues),
    (IndustryChange, "0U", IndustryChangeValues),
    (StockInformation, "0g", StockInformationValues),
    (ElwTheoretical, "0m", ElwTheoreticalValues),
    (MarketTime, "0s", MarketTimeValues),
    (ElwIndicator, "0u", ElwIndicatorValues),
    (ProgramTrading, "0w", ProgramTradingValues),
    (VolatilityInterruption, "1h", VolatilityInterruptionValues),
    (UsOrderConfirmation, "F4", UsOrderConfirmationValues),
    (UsExecution, "F5", UsExecutionValues),
    (UsTradePrice, "FE", UsTradePriceValues),
    (UsOrderBook, "FT", UsOrderBookValues),
);
