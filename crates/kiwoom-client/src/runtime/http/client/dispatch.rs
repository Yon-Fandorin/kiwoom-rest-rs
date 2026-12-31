//! 금융 변경 허용 확인과 전송 결과 해석

use kiwoom_domain::registry::financial_write_pair;
use serde::{Serialize, de::DeserializeOwned};
use serde_json::Value;

use super::{
    super::{
        ClientError, HttpRequest, HttpResponse, Page, Transport, normalize, retry_seconds,
        validate_dispatch,
    },
    Client, decode_page, new_request,
};

/// 명시적으로 실행을 허용한 금융 변경을 한 번만 전송
///
/// 실패나 취소 후 자동으로 재제출하지 않음
/// 서버 처리 여부는 별도 확인 필요
pub async fn write_once<T: Transport, Q: Serialize, R: DeserializeOwned>(
    client: &Client<T>,
    request: &Q,
    api_id: &'static str,
    path: &'static str,
) -> Result<Page<R>, ClientError> {
    client.require_write_opt_in()?;

    if !financial_write_pair(api_id, path) {
        return Err(ClientError::UnsupportedApi);
    }

    let mut request = new_request(path, api_id, request)?;
    request.financial_write_authorized = true;
    let response = send(client, request).await?;

    decode_page(response)
}

pub async fn send<T: Transport>(
    client: &Client<T>,
    request: HttpRequest,
) -> Result<HttpResponse, ClientError> {
    validate_dispatch(&request)?;
    let api_id = request.api_id;
    interpret(api_id, client.transport.execute(request).await?)
}

pub fn interpret(api_id: &str, response: HttpResponse) -> Result<HttpResponse, ClientError> {
    let response = normalize(response)?;
    if response
        .headers
        .get("api-id")
        .is_some_and(|id| id != api_id)
    {
        return Err(ClientError::Protocol("response API identifier mismatch"));
    }

    let code = response.body.get("return_code").and_then(Value::as_i64);
    let retry = response.headers.get("retry-after");
    if !(200..300).contains(&response.status) && (retry.is_some() || code.unwrap_or(0) == 0) {
        return Err(ClientError::Http {
            status: response.status,
            retry_after: retry.and_then(|value| retry_seconds(value)),
        });
    }
    match code {
        Some(0) => Ok(response),
        Some(code) => Err(ClientError::api(code, response.body["return_msg"].as_str())),
        None => Err(ClientError::Protocol("missing integer return_code")),
    }
}
