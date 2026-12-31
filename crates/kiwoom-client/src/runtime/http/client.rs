//! 호출 정책을 소유하고 페이지 수집과 전송을 하위 모듈에 맡기는 클라이언트

mod dispatch;
mod options;
mod pagination;

use std::fmt;

pub use dispatch::{interpret, send, write_once};
pub use options::ClientOptions;
pub use pagination::{read_page, read_pages};
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::{ClientError, HttpRequest, HttpResponse, Page, Transport};

/// 주입된 전송 포트로 typed 호출·페이지 수집을 관리하는 클라이언트
///
/// OAuth와 금융 변경은 한 번만 시도
/// 전송 후 오류나 취소가 발생하면 서버 처리 여부가 불명확할 수 있어 호출자가 상태를 확인해야 함
pub struct Client<T> {
    transport: T,
    options: ClientOptions,
}

impl<T> fmt::Debug for Client<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Client")
            .field("options", &self.options)
            .finish_non_exhaustive()
    }
}

impl<T: Transport> Client<T> {
    /// 정책의 안전 상한을 검증한 뒤 네트워크 연결 없이 클라이언트 구성
    ///
    /// # Errors
    ///
    /// `max_pages`가 0이거나 10,000을 초과하면 [`ClientError::InvalidRequest`] 반환
    pub fn new(transport: T, options: ClientOptions) -> Result<Self, ClientError> {
        if options.max_pages == 0 || options.max_pages > 10000 {
            return Err(ClientError::InvalidRequest("invalid client limits"));
        }
        Ok(Self { transport, options })
    }

    /// 구현된 금융 변경 메서드의 명시적 실행 허용 여부 확인
    ///
    /// # Errors
    ///
    /// `writes`가 `Deny`이면 [`ClientError::WritesDisabled`] 반환
    pub fn require_write_opt_in(&self) -> Result<(), ClientError> {
        self.options.writes.require()
    }
}

/// 금융 변경 전송에서만 설정하는 실행 허용 표시를 제외한 요청 생성
pub fn new_request<R: Serialize>(
    path: &'static str,
    api_id: &'static str,
    r: &R,
) -> Result<HttpRequest, ClientError> {
    let body =
        serde_json::to_value(r).map_err(|_| ClientError::InvalidRequest("serialization failed"))?;
    Ok(HttpRequest::read_only(path, api_id, body))
}

fn decode_page<R: DeserializeOwned>(response: HttpResponse) -> Result<Page<R>, ClientError> {
    let typed = decode(&response.body)?;
    let response_headers = response
        .headers
        .into_iter()
        .filter(|(name, _)| matches!(name.as_str(), "cont-yn" | "next-key" | "api-id"))
        .collect();
    Ok(Page::new(typed, response.body, response_headers))
}

pub fn decode<R: DeserializeOwned>(body: &Value) -> Result<R, ClientError> {
    serde_json::from_value(body.clone())
        .map_err(|_| ClientError::Protocol("typed response decode failed"))
}
