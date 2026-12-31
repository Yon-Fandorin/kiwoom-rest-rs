//! 현재 공개 웹 가이드를 바탕으로 독립적으로 작성한 차트·업종 계약
//!
//! 가격·수량·수정주가·환율 적용 값은 증권사 원본 문자열로 보존
//! 과거 원장 환율이나 배당 금액으로 해석 금지
//!
//! `exrt_appl_tp`는 차트의 환율 적용 옵션이며 수정주가로 실제 취득 원가를 확정할 수 없음

#[macro_use]
mod macros;

mod domestic;
mod gold;
mod investors;
mod sector_charts;
mod sectors;
mod us;
mod us_sectors;
mod validation;

pub use domestic::{
    DomesticMinuteRow, DomesticPeriodRow, DomesticTickRow, DomesticYearRow, Ka10079Request,
    Ka10079Response, Ka10080Request, Ka10080Response, Ka10081Request, Ka10081Response,
    Ka10082Request, Ka10082Response, Ka10083Request, Ka10083Response, Ka10094Request,
    Ka10094Response, Ka11079Request, Ka11079Response, Ka11080Request, Ka11080Response,
    Ka11081Request, Ka11081Response, Ka11082Request, Ka11082Response, Ka11083Request,
    Ka11083Response, Ka11094Request, Ka11094Response,
};
pub use gold::{
    GoldDailyRow, GoldMinuteDetailRow, GoldMinuteRow, GoldPeriodRow, GoldTickDetailRow,
    GoldTickRow, Ka50079Request, Ka50079Response, Ka50080Request, Ka50080Response, Ka50081Request,
    Ka50081Response, Ka50082Request, Ka50082Response, Ka50083Request, Ka50083Response,
    Ka50091Request, Ka50091Response, Ka50092Request, Ka50092Response,
};
pub use investors::{
    InvestorDailyRow, InvestorIntradayRow, Ka10060Request, Ka10060Response, Ka10064Request,
    Ka10064Response,
};
pub use sector_charts::{
    Ka20004Request, Ka20004Response, Ka20005Request, Ka20005Response, Ka20006Request,
    Ka20006Response, Ka20007Request, Ka20007Response, Ka20008Request, Ka20008Response,
    Ka20019Request, Ka20019Response, SectorMinuteRow, SectorPeriodRow, SectorTickRow,
};
pub use sectors::{
    AllSectorIndexRow, Ka10010Request, Ka10010Response, Ka10051Request, Ka10051Response,
    Ka20001Request, Ka20001Response, Ka20002Request, Ka20002Response, Ka20003Request,
    Ka20003Response, Ka20009Request, Ka20009Response, SectorDailyPriceRow, SectorIntradayRow,
    SectorNetBuyingRow, SectorStockRow,
};
pub use us::{
    UsDailyRow, UsIntradayRow, UsPeriodRow, Usa06010Request, Usa06010Response, Usa06011Request,
    Usa06011Response, Usa06012Request, Usa06012Response, Usa06013Request, Usa06013Response,
    Usa06014Request, Usa06014Response, Usa06015Request, Usa06015Response, Usa06016Request,
    Usa06016Response,
};
pub use us_sectors::{
    UsSectorPerformanceRow, UsSectorStockRow, Usa23000Request, Usa23000Response, Usa23100Request,
    Usa23100Response,
};
