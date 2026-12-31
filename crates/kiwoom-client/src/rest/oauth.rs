//! domain의 계약과 검증을 사용하는 auth 영역의 REST 호출

use kiwoom_core::ClientError;
use kiwoom_domain::auth::{RevokeRequest, RevokeResponse, TokenRequest, TokenResponse};

use super::Client;
use crate::runtime::{
    auth::decode_token,
    http::{
        Transport,
        client::{decode, new_request, send},
    },
};

impl<T: Transport> Client<T> {
    /// OAuth 발급을 한 번 요청하고 Bearer 형식과 공백 이외의 문자가 있는지 확인
    ///
    /// # Errors
    ///
    /// - 자격 증명 검증·직렬화·전송 실패, 브로커 거절 또는 응답 해석 실패 시 오류 반환
    /// - 토큰 유형이 `Bearer`가 아니거나 토큰이 비었거나 공백뿐이어도 거부
    pub async fn token(&self, r: &TokenRequest) -> Result<TokenResponse, ClientError> {
        r.validate()?;
        let response = send(self, new_request("/oauth2/token", "au10001", r)?).await?;
        decode_token(response.body)
    }

    /// 자동 재전송 없이 OAuth 토큰 폐기를 한 번 요청
    ///
    /// # Errors
    ///
    /// 자격 증명이나 토큰 검증 실패, 직렬화·전송 실패, 브로커 거절 또는 응답 해석 실패 시 오류 반환
    pub async fn revoke(&self, r: &RevokeRequest) -> Result<RevokeResponse, ClientError> {
        r.validate()?;
        let response = send(self, new_request("/oauth2/revoke", "au10002", r)?).await?;
        decode(&response.body)
    }
}

#[cfg(test)]
mod tests;
