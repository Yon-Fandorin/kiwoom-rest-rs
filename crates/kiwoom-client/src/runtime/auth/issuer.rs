//! 키움 발급 응답의 검증과 서버가 지정한 재발급 대기

use std::{sync::Arc, time::Duration};

use chrono::{DateTime, TimeDelta, Utc};
use kelson_http_client::{BoxError, Clock, Error, Token, TokenSource};
use kiwoom_core::ClientError;
use kiwoom_domain::auth::TokenResponse;
use serde_json::Value;

use super::ExpiryInterpreter;

// 검증 직후 만료되면 kelson이 만료 시각을 지우므로 확보하는 여유
const MIN_LIFETIME: TimeDelta = TimeDelta::seconds(1);

pub fn decode_token(body: Value) -> Result<TokenResponse, ClientError> {
    let token: TokenResponse = serde_json::from_value(body)
        .map_err(|_| ClientError::Protocol("typed response decode failed"))?;
    if token.token_type != "Bearer" || token.token.expose().trim().is_empty() {
        return Err(ClientError::Protocol("invalid token type or empty token"));
    }
    Ok(token)
}

pub fn token_source<F>(
    issue: impl Fn() -> F + Send + Sync + 'static,
    expiry: Arc<dyn ExpiryInterpreter>,
    clock: impl Clock + Clone + 'static,
) -> TokenSource
where
    F: Future<Output = Result<TokenResponse, ClientError>> + Send + 'static,
{
    let source_clock = clock.clone();
    TokenSource::builder(move |_| {
        let response = issue();
        let expiry = expiry.clone();
        let clock = clock.clone();
        async move {
            let issued = response.await.map_err(|error| match error {
                ClientError::Http {
                    retry_after: Some(seconds),
                    ..
                } => Error::retry_token_after(Duration::from_secs(seconds), error).into(),
                _ => BoxError::from(error),
            })?;
            let expires_at = expiry.interpret(&issued.expires_dt)?;
            let now: DateTime<Utc> = clock.wall_time().into();
            if expires_at - now <= MIN_LIFETIME {
                return Err("insufficient token lifetime".into());
            }
            let mut token = Token::new(issued.token.expose().try_into()?);
            token.expires_at = Some(expires_at.into());
            Ok(token)
        }
    })
    .clock(source_clock)
    .build()
}
