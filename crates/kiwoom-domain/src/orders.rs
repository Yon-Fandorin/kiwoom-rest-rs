//! 독립적으로 작성한 주문 계약
//! 금융 변경 메서드는 명시적으로 허용한 경우에만 실행
//! 금융 변경은 자동으로 재시도하지 않음
//!
//! 정수 수량은 `Decimal` 값으로 판단하므로 `1.0`도 정수로 인정하고 입력 문자열 그대로 전송
//!
//! [공지 69](https://openapi.kiwoom.com/board/Board0101View?seqid=69)의 국내 예약 접수 시간은 16:00부터 다음 영업일 07:30까지이며 SDK는 시각·영업일을 검사하지 않음
//!
//! 소수점 거래는 별도 신청이 필요하며 안내된 체결 시각은 10:00·11:00·13:00·15:00
//! SDK는 소수점 거래 가입 여부를 확인하거나 주문을 예약 실행하지 않으며 체결도 보장하지 않음

#[macro_use]
mod macros;

mod domestic;
mod domestic_reservations;
mod exchange;
mod fractional;
mod gold;
mod us;
mod us_capacity;
mod us_reservations;
mod validation;

pub use domestic::{
    CancelResponse, CreditCancelResponse, DomesticModifyResponse, DomesticOrderResponse,
    Kt10000Request, Kt10001Request, Kt10002Request, Kt10003Request, Kt10006Request, Kt10007Request,
    Kt10008Request, Kt10009Request,
};
pub use domestic_reservations::{
    DomesticReservationCancelResponse, DomesticReservationDayRow, DomesticReservationHistoryRow,
    DomesticReservationResponse, Kt03311Request, Kt03312Request, Kt03313Request, Kt03315Request,
    Kt03316Request, Kt03317Request, Kt03317Response, Kt03318Request, Kt03318Response,
    Kt03320Request, Kt03321Request,
};
pub use exchange::{Ust31302Request, Ust31302Response};
pub use fractional::{
    FractionalBalanceRow, FractionalCancelResponse, FractionalConversionRow,
    FractionalExecutionRow, FractionalOpenOrderRow, FractionalOrderResponse, FractionalStockRow,
    Ka14640Request, Ka14640Response, Kt14401Request, Kt14402Request, Kt14403Request,
    Kt14404Request, Kt14404Response, Kt14405Request, Kt14405Response, Kt14406Request,
    Kt14406Response, Kt14407Request, Kt14407Response, Kt14430Request, Kt14430Response,
    Kt14641Request, Kt14641Response,
};
pub use gold::{
    GoldModifyResponse, GoldOrderResponse, Kt50000Request, Kt50001Request, Kt50002Request,
    Kt50003Request,
};
pub use us::{
    UsBuyResponse, UsCancelResponse, UsModifyResponse, UsSellResponse, Ust20000Request,
    Ust20001Request, Ust20002Request, Ust20003Request,
};
pub use us_capacity::{Ust31490Request, Ust31490Response};
pub use us_reservations::{
    ReservationCancelResponse, ReservationDayRow, ReservationHistoryRow, ReservationResponse,
    Ust21200Request, Ust21201Request, Ust21203Request, Ust21204Request, Ust21204Response,
    Ust21205Request, Ust21205Response,
};
