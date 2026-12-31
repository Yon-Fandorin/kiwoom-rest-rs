//! 키움증권 REST·WebSocket API를 호출하는 비공식 Rust 클라이언트
//!
//! * REST 조회는 [`rest::HttpTransport`]에 환경과 [`rest::HttpAuth`]를 설정한 뒤
//!   [`rest::Client`]에서 API ID와 같은 이름의 메서드로 호출
//! * 실시간 구독과 조건검색은 [`ws::WsSession`], 확인된 구독의 재등록은 [`ws::WsRecovery`] 사용
//! * 요청·응답 타입은 [`domain`], 주문·환전의 기본 정책은 [`rest::WritePolicy::Deny`]
//!
//! # 모의투자 서버에서 삼성전자 종목 정보 조회
//!
//! ```no_run
//! use kiwoom_client::{
//!     core::{ClientError, Secret},
//!     domain::market::Ka10001Request,
//!     rest::{Client, ClientOptions, Environment, HttpAuth, HttpOptions, HttpTransport},
//! };
//!
//! async fn stock_info(token: Secret) -> Result<(), ClientError> {
//!     let http = HttpTransport::with_explicit_network_opt_in(
//!         Environment::Sandbox, HttpAuth::Fixed(token), HttpOptions::default(),
//!     )?;
//!     let client = Client::new(http, ClientOptions::default())?;
//!     let request = Ka10001Request { stk_cd: "005930".into() };
//!     for page in client.ka10001(&request).await? {
//!         println!("{:?} {:?}", page.typed.stk_nm, page.typed.cur_prc);
//!     }
//!     Ok(())
//! }
//! ```

// 호출자가 SDK의 공개 타입에 쓰인 크레이트와 같은 버전을 사용하도록 재공개
pub use chrono;
pub use kiwoom_core::{self as core, ClientError, Secret};
pub use kiwoom_domain as domain;
pub use serde_json;
pub mod auth;
pub mod rest;
mod runtime;
pub mod ws;
