//! 공개 가이드를 바탕으로 독립적으로 작성한 분석 조회 계약과 타입
//!
//! 금액·수량은 원본 문자열로 보존
//! 평가나 원장 값은 추론하지 않음
//!
//! `ka10020`·`ka10022`·`ka10023`·`ka10030`·`ka10033`·`ka10038`·`ka10062`는 길이보다 코드 목록 우선
//! `ka10020.trde_qty_tp`의 `00100`은 `0100`으로 줄일 수 없음
//!
//! `ka10038`은 시작일과 종료일 중 하나만 보내도 SDK 검사를 통과하나 서버 수용 여부는 미확인
//! `ka10040`·`ka10053`의 `qry_dt`·`qry_tm`과 `ka52301`의 `sell_uv`·`buy_uv`는 가이드에서 검토 중
//!
//! `ka11310`·`ka11370`은 입력 길이 명시가 없으며 `mrkt_tp` 코드 목록에 각각 `000`과 `0` 기재
//! `ka11310`의 `trde_prica_cnd_min_sgin`은 가이드 철자 그대로 사용
//! 사용자 지정 시에도 가격·시가총액·거래대금 범위의 누락·역순을 검사하지 않음
//!
//! 미국 순위별로 `stex_tp`의 `2`와 `3`이 가리키는 나스닥·아멕스가 뒤바뀌므로 각 표의 코드 유지
//! `usa24120`·`usa24121`의 `trde_prica`는 누적 거래대금으로 설명하나 단위는 ‘주’로 표기
//!
//! `usa24162`는 응답 표의 `result_list`를 사용하며 예시의 `result_lsit`은 수신 시 `extra`에 보존
//! 실제 서버가 쓰는 필드명은 미확인

#[macro_use]
mod macros;

mod domestic_rankings;
mod flows;
mod us_rankings;
mod validation;
mod watchlists;

pub use domestic_rankings::*;
pub use flows::{
    Ka10008Request, Ka10008Response, Ka10008Row, Ka10014Request, Ka10014Response, Ka10014Row,
    Ka10068Request, Ka10068Response, Ka10068Row, Ka10069Request, Ka10069Response, Ka10069Row,
    Ka10131Request, Ka10131Response, Ka10131Row, Ka20068Request, Ka20068Response, Ka20068Row,
    Ka52301Request, Ka52301Response, Ka52301Row, Ka90012Request, Ka90012Response, Ka90012Row,
};
pub use us_rankings::*;
pub use watchlists::{
    Ka01300Request, Ka01300Response, Ka01300Row, Ka01301Request, Ka01301Response, Ka01301Row,
    Usa20200Request, Usa20200Response, Usa20200Row, Usa20201Request, Usa20201Response, Usa20201Row,
};
