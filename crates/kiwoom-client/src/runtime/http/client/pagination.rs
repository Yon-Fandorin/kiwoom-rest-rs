//! 조회의 단일 페이지 호출과 연속 페이지 수집

use std::collections::BTreeSet;

use kiwoom_domain::registry::read_only_pair;
use serde::{Serialize, de::DeserializeOwned};

use super::{
    super::{ClientError, HttpRequest, Page, Transport, valid_control_value},
    Client, decode_page,
    dispatch::send,
    new_request,
};

const MAX_CURSOR_BYTES: usize = 50;

/// 크레이트의 typed 요청이 공유하는 단일 페이지 조회·응답 검증 흐름
pub async fn read_page<T: Transport, Q: Serialize, R: DeserializeOwned>(
    client: &Client<T>,
    body: &Q,
    api_id: &'static str,
    path: &'static str,
    continuation: Option<&str>,
) -> Result<Page<R>, ClientError> {
    if !read_only_pair(api_id, path) {
        return Err(ClientError::UnsupportedApi);
    }

    if continuation.is_some_and(|key| {
        key.len() > MAX_CURSOR_BYTES || key.trim().is_empty() || !valid_control_value(key)
    }) {
        return Err(ClientError::InvalidRequest("invalid continuation cursor"));
    }

    let mut request = new_request(path, api_id, body)?;
    request.continuation = continuation.map(str::to_owned);
    let response = send(client, request).await?;

    decode_page(response)
}

/// 크레이트의 구체적인 DTO 메서드가 공유하는 읽기 페이지 수집 흐름
pub async fn read_pages<T: Transport, Q: Serialize, R: DeserializeOwned>(
    client: &Client<T>,
    request: &Q,
    api_id: &'static str,
    path: &'static str,
) -> Result<Vec<Page<R>>, ClientError> {
    if !read_only_pair(api_id, path) {
        return Err(ClientError::UnsupportedApi);
    }

    pages(client, new_request(path, api_id, request)?).await
}

async fn pages<T: Transport, R: DeserializeOwned>(
    client: &Client<T>,
    mut request: HttpRequest,
) -> Result<Vec<Page<R>>, ClientError> {
    let mut pages = Vec::new();
    let mut seen = BTreeSet::new();

    for _ in 0..client.options.max_pages {
        let response = send(client, request.clone()).await?;

        let continuation = match response.headers.get("cont-yn").map(String::as_str) {
            None | Some("N") | Some("") => None,
            Some("Y") => {
                let key = response
                    .headers
                    .get("next-key")
                    .filter(|s| !s.trim().is_empty() && s.len() <= MAX_CURSOR_BYTES)
                    .ok_or(ClientError::Protocol("continuation requires next-key"))?;
                if !seen.insert(key.clone()) {
                    return Err(ClientError::Protocol("repeated pagination cursor"));
                }

                Some(key.clone())
            },
            _ => return Err(ClientError::Protocol("invalid cont-yn header")),
        };

        pages.push(decode_page(response)?);

        match continuation {
            None => return Ok(pages),
            Some(key) => request.continuation = Some(key),
        }
    }

    // 페이지 상한에 도달한 부분 이력을 완료된 조회로 반환하지 않음
    Err(ClientError::PageLimit)
}
