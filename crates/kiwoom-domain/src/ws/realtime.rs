//! 공개 문서를 바탕으로 독립적으로 작성한 실시간 FID 계약
//! 이 모듈에서는 소켓을 열지 않음
//! 증권사의 가격·수량·환율을 변환하지 않음
//! 피드 등록·해제 요청은 [`ws::subscription`](super::subscription)에서 구성
//!
//! 제목이 불분명한 `0u`는 메뉴와 필드를 근거로 ELW 지표로 분류하며 업종 등락 `0U`와 구분
//!
//! 주문·잔고 알림에 계좌 정보가 포함될 수 있음
//! 실현손익·환율 필드만으로 배당금·순결제액·과거 환산 환율을 확정할 수 없음

mod frame;
mod payloads;

pub use frame::{RealtimeFrame, RealtimeItem, decode_realtime};
pub use payloads::{
    AfterHoursQuoteValues, BestQuoteValues, CONTRACT_IDS, DomesticBalanceValues,
    DomesticOrderBookValues, DomesticOrderValues, ElwIndicatorValues, ElwTheoreticalValues,
    EtfNavValues, ExpectedExecutionValues, IndustryChangeValues, IndustryIndexValues,
    InternationalGoldValues, MarketTimeValues, ProgramTradingValues, RealtimePayload, RealtimeType,
    StockBrokerValues, StockExecutionValues, StockInformationValues, StockQuoteValues,
    UsExecutionValues, UsOrderBookValues, UsOrderConfirmationValues, UsTradePriceValues,
    VolatilityInterruptionValues,
};
