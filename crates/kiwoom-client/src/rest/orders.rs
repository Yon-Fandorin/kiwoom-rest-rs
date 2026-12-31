//! domain의 계약과 검증을 사용하는 orders 영역의 REST 호출

use kiwoom_core::{ClientError, Page};
use kiwoom_domain::orders::{
    CancelResponse, CreditCancelResponse, DomesticModifyResponse, DomesticOrderResponse,
    DomesticReservationCancelResponse, DomesticReservationResponse, FractionalCancelResponse,
    FractionalOrderResponse, GoldModifyResponse, GoldOrderResponse, Ka14640Request,
    Ka14640Response, Kt03311Request, Kt03312Request, Kt03313Request, Kt03315Request,
    Kt03316Request, Kt03317Request, Kt03317Response, Kt03318Request, Kt03318Response,
    Kt03320Request, Kt03321Request, Kt10000Request, Kt10001Request, Kt10002Request, Kt10003Request,
    Kt10006Request, Kt10007Request, Kt10008Request, Kt10009Request, Kt14401Request, Kt14402Request,
    Kt14403Request, Kt14404Request, Kt14404Response, Kt14405Request, Kt14405Response,
    Kt14406Request, Kt14406Response, Kt14407Request, Kt14407Response, Kt14430Request,
    Kt14430Response, Kt14641Request, Kt14641Response, Kt50000Request, Kt50001Request,
    Kt50002Request, Kt50003Request, ReservationCancelResponse, ReservationResponse, UsBuyResponse,
    UsCancelResponse, UsModifyResponse, UsSellResponse, Ust20000Request, Ust20001Request,
    Ust20002Request, Ust20003Request, Ust21200Request, Ust21201Request, Ust21203Request,
    Ust21204Request, Ust21204Response, Ust21205Request, Ust21205Response, Ust31302Request,
    Ust31302Response, Ust31490Request, Ust31490Response,
};

use super::Client;
use crate::runtime::http::{
    Transport,
    client::{read_pages, write_once},
};

mutation!(
    kt10000,
    Kt10000Request,
    DomesticOrderResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt10001,
    Kt10001Request,
    DomesticOrderResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt10002,
    Kt10002Request,
    DomesticModifyResponse,
    "/api/dostk/ordr"
);
mutation!(kt10003, Kt10003Request, CancelResponse, "/api/dostk/ordr");
mutation!(
    kt10006,
    Kt10006Request,
    DomesticOrderResponse,
    "/api/dostk/crdordr"
);
mutation!(
    kt10007,
    Kt10007Request,
    DomesticOrderResponse,
    "/api/dostk/crdordr"
);
mutation!(
    kt10008,
    Kt10008Request,
    DomesticModifyResponse,
    "/api/dostk/crdordr"
);
mutation!(
    kt10009,
    Kt10009Request,
    CreditCancelResponse,
    "/api/dostk/crdordr"
);
mutation!(
    kt50000,
    Kt50000Request,
    GoldOrderResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt50001,
    Kt50001Request,
    GoldOrderResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt50002,
    Kt50002Request,
    GoldModifyResponse,
    "/api/dostk/ordr"
);
mutation!(kt50003, Kt50003Request, CancelResponse, "/api/dostk/ordr");

mutation!(
    kt03311,
    Kt03311Request,
    DomesticReservationResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt03312,
    Kt03312Request,
    DomesticReservationResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt03313,
    Kt03313Request,
    DomesticReservationCancelResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt03315,
    Kt03315Request,
    DomesticReservationResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt03316,
    Kt03316Request,
    DomesticReservationResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt03320,
    Kt03320Request,
    DomesticReservationResponse,
    "/api/dostk/ordr"
);
mutation!(
    kt03321,
    Kt03321Request,
    DomesticReservationResponse,
    "/api/dostk/ordr"
);
read!(kt03317, Kt03317Request, Kt03317Response, "/api/dostk/ordr");
read!(kt03318, Kt03318Request, Kt03318Response, "/api/dostk/ordr");

mutation!(
    kt14401,
    Kt14401Request,
    FractionalOrderResponse,
    "/api/dostk/frac"
);
mutation!(
    kt14402,
    Kt14402Request,
    FractionalOrderResponse,
    "/api/dostk/frac"
);
mutation!(
    kt14403,
    Kt14403Request,
    FractionalCancelResponse,
    "/api/dostk/frac"
);
read!(ka14640, Ka14640Request, Ka14640Response, "/api/dostk/frac");
read!(kt14404, Kt14404Request, Kt14404Response, "/api/dostk/frac");
read!(kt14405, Kt14405Request, Kt14405Response, "/api/dostk/frac");
read!(kt14406, Kt14406Request, Kt14406Response, "/api/dostk/frac");
read!(kt14407, Kt14407Request, Kt14407Response, "/api/dostk/frac");
read!(kt14430, Kt14430Request, Kt14430Response, "/api/dostk/frac");
read!(kt14641, Kt14641Request, Kt14641Response, "/api/dostk/frac");

mutation!(ust20000, Ust20000Request, UsBuyResponse, "/api/us/ordr");
mutation!(ust20001, Ust20001Request, UsSellResponse, "/api/us/ordr");
mutation!(ust20002, Ust20002Request, UsModifyResponse, "/api/us/ordr");
mutation!(ust20003, Ust20003Request, UsCancelResponse, "/api/us/ordr");
mutation!(
    ust21200,
    Ust21200Request,
    ReservationResponse,
    "/api/us/ordr"
);
mutation!(
    ust21201,
    Ust21201Request,
    ReservationResponse,
    "/api/us/ordr"
);
mutation!(
    ust21203,
    Ust21203Request,
    ReservationCancelResponse,
    "/api/us/ordr"
);
read!(ust21204, Ust21204Request, Ust21204Response, "/api/us/ordr");
read!(ust21205, Ust21205Request, Ust21205Response, "/api/us/ordr");
read!(ust31490, Ust31490Request, Ust31490Response, "/api/us/ordr");
mutation!(
    ust31302,
    Ust31302Request,
    Ust31302Response,
    "/api/us/exchange"
);
