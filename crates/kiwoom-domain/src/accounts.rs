//! 계좌 조회 계약과 원본 문자열의 부호·패딩·빈 값 보존
//! 당일이나 기본 날짜를 뜻하는 빈 문자열은 날짜 필드 생략과 구분
//! `kt50030`·`kt50031`·`kt50032`·`kt50075`에서 `stk_cd`를 생략하면 종목 필터를 보내지 않음
//!
//! `kt00015`·`ust21100`의 최대 조회 기간과 배당 이력의 완전성은 미확인
//! 배당·세금·환율 필드만으로 세금 구성, 순결제액이나 과거 원화 환산 기준을 확정할 수 없음
//!
//! 거래 이력 `kt00015`·`ust21100`의 요청·응답도 계좌 계약에 포함
//! 각 API 계약에서 요청 검증
//! 내부 검증 모듈에서 공통 필드와 기간 검사

mod domestic;
mod transactions;
mod us;
mod validation;

pub use domestic::*;
pub use transactions::{
    DomesticTransaction, DomesticTransactionType, Kt00015Request, Kt00015Response, UsTransaction,
    UsTransactionType, Ust21100Request, Ust21100Response,
};
pub use us::*;
