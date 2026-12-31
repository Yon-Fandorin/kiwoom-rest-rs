//! REST와 WebSocket에서 공유하는 인증 계약과 토큰 공급원
//!
//! [`TokenSource::builder`]에 전달하는 발급 함수는 [`SecretString`]으로 만든 [`Token`]이나
//! [`BoxError`]를 반환

pub use kelson_http_client::{BoxError, SecretString, Token, TokenSource};
pub use kiwoom_domain::auth::*;

pub use crate::runtime::auth::{
    CompactExpiryWithOffset, ExpiryInterpretationError, ExpiryInterpreter,
};
