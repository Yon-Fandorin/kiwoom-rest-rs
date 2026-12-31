//! 키움증권 API의 요청·응답 타입, 입력 검증과 WebSocket 메시지 디코딩
//!
//! 종목 정보는 [`market::Ka10001Request`], 계좌 조회는 [`accounts`],
//! 주문과 환전은 [`orders`]에서 요청 타입 확인
//!
//! 실시간 구독은 [`ws::subscription`], 체결 등 실시간 메시지 해석은
//! [`ws::realtime::decode_realtime`], 조건검색은 [`ws::conditions`] 사용
//!
//! 요청·응답·행과 실시간 데이터의 API ID를 누르면 키움 공식 가이드로 이동
//! 브로커 필드의 뜻은 해당 페이지의 요청·응답 표에서 원래 필드명이나 FID로 확인
//! `extra` 등 SDK가 정의한 필드는 각 타입에서 직접 설명
//!
//! 네트워크 없이 계약을 검증할 수 있으며 인증·전송·세션 관리는 `kiwoom-client`에서 담당
//!
//! `kt20017`·`ka10103`·`kt10001`~`kt10003`·`kt10007`~`kt10009`의 `stk_cd`는 설명상 6자리이나
//! SDK는 길이 열에 따라 최대 12자까지 허용하며 6자리 외 값의 서버 수용 여부는 미확인
//!
//! [공지 71](https://openapi.kiwoom.com/board/Board0101View?seqid=71)에 따라 2026-12-07부터 미국 영업일 경계가 동부 시각 04:00에서 20:30으로 변경(한국 10:30, 미국 서머타임 중 09:30)
//! `usa06012`~`usa06016`·`usa20151`·`usa20590`의 `bus_dt`와 `FE`의 `50001`은 체결일·시각과 별개

pub use kiwoom_core::{ClientError, Secret};

#[macro_use]
mod macros;

pub mod accounts;
pub mod analytics;
pub mod auth;
pub mod charts;
pub mod common;
mod dates;
pub mod market;
pub mod orders;
pub mod products;
pub mod registry;
mod symbols;
pub mod ws;
