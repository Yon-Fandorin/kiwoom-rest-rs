//! domain의 계약과 검증을 사용하는 products 영역의 REST 호출

use kiwoom_core::{ClientError, Page};
use kiwoom_domain::products::{
    Ka06550Request, Ka06550Response, Ka10048Request, Ka10048Response, Ka10050Request,
    Ka10050Response, Ka10106Request, Ka10106Response, Ka10107Request, Ka10107Response,
    Ka30001Request, Ka30001Response, Ka30002Request, Ka30002Response, Ka30003Request,
    Ka30003Response, Ka30004Request, Ka30004Response, Ka30005Request, Ka30005Response,
    Ka30009Request, Ka30009Response, Ka30010Request, Ka30010Response, Ka30011Request,
    Ka30011Response, Ka30012Request, Ka30012Response, Ka40001Request, Ka40001Response,
    Ka40002Request, Ka40002Response, Ka40003Request, Ka40003Response, Ka40004Request,
    Ka40004Response, Ka40006Request, Ka40006Response, Ka40007Request, Ka40007Response,
    Ka40008Request, Ka40008Response, Ka40009Request, Ka40009Response, Ka40010Request,
    Ka40010Response, Ka90001Request, Ka90001Response, Ka90002Request, Ka90002Response,
    Usa24300Request, Usa24300Response, Ust31300Request, Ust31300Response, Ust31301Request,
    Ust31301Response,
};

use super::Client;
use crate::runtime::http::{Transport, client::read_pages};

read!(ka10048, Ka10048Request, Ka10048Response, "/api/dostk/elw");
read!(ka10050, Ka10050Request, Ka10050Response, "/api/dostk/elw");
read!(ka30001, Ka30001Request, Ka30001Response, "/api/dostk/elw");
read!(ka30002, Ka30002Request, Ka30002Response, "/api/dostk/elw");
read!(ka30003, Ka30003Request, Ka30003Response, "/api/dostk/elw");
read!(ka30004, Ka30004Request, Ka30004Response, "/api/dostk/elw");
read!(ka30005, Ka30005Request, Ka30005Response, "/api/dostk/elw");
read!(ka30009, Ka30009Request, Ka30009Response, "/api/dostk/elw");
read!(ka30010, Ka30010Request, Ka30010Response, "/api/dostk/elw");
read!(ka30011, Ka30011Request, Ka30011Response, "/api/dostk/elw");
read!(ka30012, Ka30012Request, Ka30012Response, "/api/dostk/elw");

read!(ka40001, Ka40001Request, Ka40001Response, "/api/dostk/etf");
read!(ka40002, Ka40002Request, Ka40002Response, "/api/dostk/etf");
read!(ka40003, Ka40003Request, Ka40003Response, "/api/dostk/etf");
read!(ka40004, Ka40004Request, Ka40004Response, "/api/dostk/etf");
read!(ka40006, Ka40006Request, Ka40006Response, "/api/dostk/etf");
read!(ka40007, Ka40007Request, Ka40007Response, "/api/dostk/etf");
read!(ka40008, Ka40008Request, Ka40008Response, "/api/dostk/etf");
read!(ka40009, Ka40009Request, Ka40009Response, "/api/dostk/etf");
read!(ka40010, Ka40010Request, Ka40010Response, "/api/dostk/etf");

read!(ka06550, Ka06550Request, Ka06550Response, "/api/dostk/thme");
read!(ka10106, Ka10106Request, Ka10106Response, "/api/dostk/thme");
read!(ka10107, Ka10107Request, Ka10107Response, "/api/dostk/thme");
read!(ka90001, Ka90001Request, Ka90001Response, "/api/dostk/thme");
read!(ka90002, Ka90002Request, Ka90002Response, "/api/dostk/thme");

read!(
    usa24300,
    Usa24300Request,
    Usa24300Response,
    "/api/us/invtinfo"
);

read!(
    ust31300,
    Ust31300Request,
    Ust31300Response,
    "/api/us/exchange"
);
read!(
    ust31301,
    Ust31301Request,
    Ust31301Response,
    "/api/us/exchange"
);
