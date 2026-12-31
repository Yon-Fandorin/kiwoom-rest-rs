//! HTTP 요청·응답 계약과 전송 포트, 금융 실행 정책과 전송 전 검사

pub mod client;
mod transport;

use std::{collections::BTreeMap, fmt};

use async_trait::async_trait;
pub use client::{Client, ClientOptions};
use kelson_http_client::{
    http::{HeaderMap, header::RETRY_AFTER},
    retry_after,
};
pub use kiwoom_core::{ClientError, Environment, Page};
use kiwoom_domain::registry::{financial_write_pair, implemented_pair};
use serde_json::Value;
pub use transport::{HttpAuth, HttpOptions, HttpTransport};

/// 기본적으로 실행을 차단하는 금융 변경 정책
#[derive(Debug, Clone, Copy, Default)]
pub enum WritePolicy {
    /// 전송 전에 금융 변경을 차단함
    #[default]
    Deny,

    /// 호출자가 금융 변경을 허용함
    /// 자동 재시도는 허용하지 않음
    ExplicitOptIn,
}

impl WritePolicy {
    /// 금융 변경을 명시적으로 허용하지 않으면 오류 반환
    ///
    /// # Errors
    ///
    /// 정책이 [`WritePolicy::Deny`]이면 [`ClientError::WritesDisabled`] 반환
    pub fn require(self) -> Result<(), ClientError> {
        match self {
            Self::Deny => Err(ClientError::WritesDisabled),
            Self::ExplicitOptIn => Ok(()),
        }
    }
}

/// 주입된 전송 포트에 전달할 HTTP 요청과 비공개 금융 실행 허용 표시
///
/// 복제본에는 금융 실행 허용이 유지되지 않으므로 [`HttpTransport`]에 원본을 그대로 넘겨야 함
pub struct HttpRequest {
    /// 허용 목록에서 확인할 API 경로
    pub path: &'static str,

    /// `api-id` 헤더에 사용할 API 식별자
    pub api_id: &'static str,

    /// 후속 페이지의 `next-key` 값
    ///
    /// 값이 있으면 `cont-yn: Y` 전송
    pub continuation: Option<String>,

    /// 브로커에 직렬화할 JSON 본문
    pub body: Value,

    // 명시적 쓰기 정책을 통과한 클라이언트만 설정 가능
    // 외부 생성자에서는 설정 불가
    financial_write_authorized: bool,
}

impl HttpRequest {
    /// mock 포트 등에서 사용할 요청 생성
    ///
    /// 금융 실행 허용 표시는 설정 불가
    pub fn read_only(path: &'static str, api_id: &'static str, body: Value) -> Self {
        Self {
            path,
            api_id,
            continuation: None,
            body,
            financial_write_authorized: false,
        }
    }
}

impl Clone for HttpRequest {
    fn clone(&self) -> Self {
        Self {
            path: self.path,
            api_id: self.api_id,
            continuation: self.continuation.clone(),
            body: self.body.clone(),
            financial_write_authorized: false,
        }
    }
}

impl fmt::Debug for HttpRequest {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpRequest")
            .field("path", &self.path)
            .field("api_id", &self.api_id)
            .field("body", &"[REDACTED]")
            .field("continuation", &"[REDACTED]")
            .finish()
    }
}

/// HTTP 상태, 응답 헤더와 원본 JSON을 보존한 전송 결과
#[derive(Clone)]
pub struct HttpResponse {
    /// 2xx 본문의 거절 판정을 반영한 HTTP 상태 코드
    pub status: u16,

    /// 연속 조회와 재시도 판단에 사용할 응답 헤더
    pub headers: BTreeMap<String, String>,

    /// 서버의 원본 JSON
    /// `HttpTransport`는 4xx·5xx에서 64 KiB 이하의 완전한 JSON만 보존
    /// 오류 본문을 얻지 못했거나 3xx이면 `Null`
    pub body: Value,
}

// 본문과 헤더 값에는 계좌 자료나 토큰이 있을 수 있어 이름만 표시
impl fmt::Debug for HttpResponse {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpResponse")
            .field("status", &self.status)
            .field("headers", &self.headers.keys())
            .finish_non_exhaustive()
    }
}

// 연속 조회·상관관계·재시도에 사용하는 헤더는 단일 값만 허용
const CONTROL_HEADERS: &[&str] = &["cont-yn", "next-key", "api-id", "retry-after"];

/// 논리적 호출 한 건의 인증과 전송 정책을 소유하는 포트
#[async_trait]
pub trait Transport: Send + Sync {
    /// 조회 외에는 자동 재전송 없이 한 번만 시도
    ///
    /// # Errors
    ///
    /// 전송 실패나 응답 오류 반환, 취소와 실패만으로는 서버 처리 여부 확인 불가
    async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError>;
}

/// 등록된 API·경로 쌍과 금융 실행 허용 표시를 전송 전에 확인하는 검사
pub fn validate_dispatch(request: &HttpRequest) -> Result<(), ClientError> {
    if !implemented_pair(request.api_id, request.path) {
        return Err(ClientError::UnsupportedApi);
    }
    if financial_write_pair(request.api_id, request.path) && !request.financial_write_authorized {
        return Err(ClientError::WritesDisabled);
    }
    Ok(())
}

/// 헤더 이름을 소문자로 통일하고 제어 헤더의 중복과 잘못된 값을 거부한 응답
pub fn normalize(mut response: HttpResponse) -> Result<HttpResponse, ClientError> {
    let mut headers = BTreeMap::new();
    for (name, value) in response.headers {
        let name = name.to_ascii_lowercase();
        if CONTROL_HEADERS.contains(&name.as_str()) {
            if !valid_control_value(&value) {
                return Err(ClientError::Protocol("invalid HTTP control header"));
            }
            if headers.contains_key(&name) {
                return Err(ClientError::Protocol("duplicate HTTP control header"));
            }
        }
        headers.insert(name, value);
    }
    response.headers = headers;
    Ok(response)
}

fn valid_control_value(value: &str) -> bool {
    value.is_ascii() && !value.bytes().any(|byte| byte.is_ascii_control())
}

// 공용 오류의 초 단위 표현으로 옮길 때 양수 소수초는 올림
fn retry_seconds(raw: &str) -> Option<u64> {
    let mut headers = HeaderMap::new();
    headers.insert(RETRY_AFTER, raw.parse().ok()?);
    let delay = retry_after(&headers)?;
    Some(
        delay
            .as_secs()
            .saturating_add(u64::from(delay.subsec_nanos() != 0)),
    )
}

#[cfg(test)]
mod tests;
