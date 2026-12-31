//! HTTP 발급과 WebSocket LOGIN이 공유하는 인증 판정

mod expiry;
mod issuer;

pub use expiry::{CompactExpiryWithOffset, ExpiryInterpretationError, ExpiryInterpreter};
pub use issuer::{decode_token, token_source};
pub use kelson_http_client::TokenSource;
use kiwoom_core::ClientError;

pub fn token_rejected(error: &ClientError) -> bool {
    matches!(
        error,
        ClientError::Api {
            return_code: 8005,
            ..
        } | ClientError::Api {
            detail_code: Some(8005),
            ..
        }
    )
}
