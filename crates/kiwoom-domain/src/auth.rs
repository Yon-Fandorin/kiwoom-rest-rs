//! OAuth 토큰 발급·폐기 요청과 응답, 입력 검증 계약
//!
//! 자격 증명은 `Secret`으로 감싸서 보관
//! 전송 전에 빈 문자열이나 공백뿐인 값은 거부

use serde::{Deserialize, Serialize};

use crate::{ClientError, Secret};

/// [`au10001`](https://openapi.kiwoom.com/guide/apiGuideContents/a1/au10001) 접근 토큰 발급 요청
#[derive(Debug, Serialize)]
pub struct TokenRequest {
    grant_type: &'static str,
    appkey: Secret,
    secretkey: Secret,
}

impl TokenRequest {
    /// 앱 키와 시크릿으로 `client_credentials` 방식의 발급 요청 생성
    pub fn new(appkey: Secret, secretkey: Secret) -> Self {
        Self {
            grant_type: "client_credentials",
            appkey,
            secretkey,
        }
    }

    /// 토큰 발급에 필요한 자격 증명 검사
    ///
    /// # Errors
    ///
    /// 앱 키나 시크릿이 비었거나 공백뿐이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if self.appkey.expose().trim().is_empty() || self.secretkey.expose().trim().is_empty() {
            return Err(ClientError::InvalidRequest(
                "required OAuth credentials are empty",
            ));
        }
        Ok(())
    }
}

/// [`au10001`](https://openapi.kiwoom.com/guide/apiGuideContents/a1/au10001) 접근 토큰 발급 응답
#[derive(Debug, Deserialize)]
#[non_exhaustive]
pub struct TokenResponse {
    /// 시간대를 해석하지 않은 증권사의 토큰 만료 시각 원문
    pub expires_dt: String,

    pub token_type: String,
    pub token: Secret,
}

/// [`au10002`](https://openapi.kiwoom.com/guide/apiGuideContents/a2/au10002) 접근 토큰 폐기 요청
#[derive(Debug, Serialize)]
pub struct RevokeRequest {
    appkey: Secret,
    secretkey: Secret,
    token: Secret,
}

impl RevokeRequest {
    /// 앱 키와 시크릿에 폐기할 토큰을 함께 담은 요청 생성
    pub fn new(appkey: Secret, secretkey: Secret, token: Secret) -> Self {
        Self {
            appkey,
            secretkey,
            token,
        }
    }

    /// 폐기할 토큰과 발급에 사용한 자격 증명 검사
    ///
    /// # Errors
    ///
    /// 앱 키·시크릿·토큰 중 하나라도 비었거나 공백뿐이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if [&self.appkey, &self.secretkey, &self.token]
            .into_iter()
            .any(|value| value.expose().trim().is_empty())
        {
            return Err(ClientError::InvalidRequest(
                "app key, secret or token is empty",
            ));
        }
        Ok(())
    }
}

/// [`au10002`](https://openapi.kiwoom.com/guide/apiGuideContents/a2/au10002) 접근 토큰 폐기 응답
///
/// 공개 토큰 폐기 가이드에 추가 응답 필드 없음
#[derive(Debug, Deserialize)]
#[non_exhaustive]
pub struct RevokeResponse {
    pub return_code: i64,
}
