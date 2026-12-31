//! 재전송 판정에 쓸 HTTP 상태와 원본 응답의 제어 헤더 검사

use kelson_http_client::http::{HeaderMap, StatusCode};
use kiwoom_core::ClientError;
use serde_json::Value;

use super::super::{CONTROL_HEADERS, valid_control_value};
use crate::runtime::auth::token_rejected;

pub fn status_from_body(status: StatusCode, _: &HeaderMap, bytes: &[u8]) -> StatusCode {
    if !status.is_success() {
        return status;
    }
    let Ok(body) = serde_json::from_slice::<Value>(bytes) else {
        return status;
    };
    let Some(code) = body["return_code"].as_i64().filter(|&code| code != 0) else {
        return status;
    };
    let error = ClientError::api(code, body["return_msg"].as_str());
    let limited = |value| (1700..=1702).contains(&value);
    if token_rejected(&error) {
        StatusCode::UNAUTHORIZED
    } else if limited(code)
        || matches!(error, ClientError::Api { detail_code: Some(n), .. } if limited(n))
    {
        StatusCode::TOO_MANY_REQUESTS
    } else {
        status
    }
}

pub fn validate_headers(headers: &HeaderMap, api_id: &str) -> Result<(), ClientError> {
    for name in CONTROL_HEADERS {
        let mut values = headers.get_all(*name).iter();
        if let Some(value) = values.next()
            && !value.to_str().is_ok_and(valid_control_value)
        {
            return Err(ClientError::Protocol("invalid HTTP control header"));
        }
        if values.next().is_some() {
            return Err(ClientError::Protocol("duplicate HTTP control header"));
        }
    }
    if headers.get("api-id").is_some_and(|id| id != api_id) {
        return Err(ClientError::Protocol("response API identifier mismatch"));
    }
    Ok(())
}
