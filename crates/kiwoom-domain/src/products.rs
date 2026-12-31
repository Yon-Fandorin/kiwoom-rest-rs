//! 현재 공개 HTML 필드 표를 바탕으로 독립적으로 작성한 계약
//! 소수 값을 담은 증권사 문자열의 부호·패딩·소수 자릿수 보존
//! 경제적 의미는 변환하지 않음
//!
//! ELW·ETF 예시마다 소수 자릿수 기준이 달라 보이므로 일괄 환산하지 않음
//!
//! `ka06550`·`ka90002`의 `date_tp`는 표의 길이 열에 1, 설명에 1~99일로 기재
//! SDK는 1~99일을 두 자리까지 허용하며 서버가 두 자리 값을 받는지는 미확인
//!
//! `ust31300`·`ust31301`은 과거 기준일을 지정할 수 없으며 조회 환율은 실행 전 변동 가능

#[macro_use]
mod macros;

mod elw;
mod etf;
mod exchange;
mod themes;
mod us_research;
mod validation;

pub use elw::{
    Ka10048Request, Ka10048Response, Ka10048Row, Ka10050Request, Ka10050Response, Ka10050Row,
    Ka30001Request, Ka30001Response, Ka30001Row, Ka30002Request, Ka30002Response, Ka30002Row,
    Ka30003Request, Ka30003Response, Ka30003Row, Ka30004Request, Ka30004Response, Ka30004Row,
    Ka30005Request, Ka30005Response, Ka30005Row, Ka30009Request, Ka30009Response, Ka30009Row,
    Ka30010Request, Ka30010Response, Ka30010Row, Ka30011Request, Ka30011Response, Ka30011Row,
    Ka30012Request, Ka30012Response,
};
pub use etf::{
    Ka40001Request, Ka40001Response, Ka40001Row, Ka40002Request, Ka40002Response, Ka40003Request,
    Ka40003Response, Ka40003Row, Ka40004Request, Ka40004Response, Ka40004Row, Ka40006Request,
    Ka40006Response, Ka40006Row, Ka40007Request, Ka40007Response, Ka40007Row, Ka40008Request,
    Ka40008Response, Ka40008Row, Ka40009Request, Ka40009Response, Ka40009Row, Ka40010Request,
    Ka40010Response, Ka40010Row,
};
pub use exchange::{Ust31300Request, Ust31300Response, Ust31301Request, Ust31301Response};
pub use themes::{
    Ka06550Request, Ka06550Response, Ka06550Row, Ka10106Request, Ka10106Response, Ka10106Row,
    Ka10107Request, Ka10107Response, Ka10107Row, Ka90001Request, Ka90001Response, Ka90001Row,
    Ka90002Request, Ka90002Response, Ka90002Row,
};
pub use us_research::{Usa24300Request, Usa24300Response, Usa24300Row};
