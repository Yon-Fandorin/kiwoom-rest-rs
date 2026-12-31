//! 키움 HTTP 요청의 인증, 호출 한도와 재전송 정책

mod limits;
mod options;
mod status;

use std::{fmt, time::Duration};

use async_trait::async_trait;
use kelson_http_client::{
    Auth, Clock, Error, HttpClient, RateLimit, Resend, TokenSource, http::header, reqwest::Response,
};
use kelson_time::SystemClock;
use kiwoom_domain::registry::read_only_pair;
use limits::Limits;
pub use options::{HttpAuth, HttpOptions};
use rustls::ClientConfig;
use serde_json::Value;
use status::{status_from_body, validate_headers};

use super::{
    ClientError, Environment, HttpRequest, HttpResponse, Transport,
    client::{interpret, new_request},
    valid_control_value, validate_dispatch,
};
use crate::runtime::{
    auth::{decode_token, token_source},
    tls,
};

/// 인증 없는 OAuth 요청과 인증이 필요한 요청의 전체 호출 간격을 공유하는 전송기
pub struct HttpTransport {
    api: HttpClient,
    oauth: HttpClient,
    limits: Option<Limits>,
    tokens: Option<TokenSource>,
}

impl fmt::Debug for HttpTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpTransport").finish_non_exhaustive()
    }
}

impl HttpTransport {
    /// 고정된 브로커 주소와 내장 신뢰 목록으로 HTTP 전송기 구성
    ///
    /// # Errors
    ///
    /// 잘못된 인증 입력이나 호출 한도, TLS 또는 HTTP 구성 실패
    pub fn with_explicit_network_opt_in(
        environment: Environment,
        auth: HttpAuth,
        options: HttpOptions,
    ) -> Result<Self, ClientError> {
        let base = match environment {
            Environment::Production => "https://api.kiwoom.com",
            Environment::Sandbox => "https://mockapi.kiwoom.com",
        };
        Self::build(base, auth, options, SystemClock, tls::client_config()?)
    }

    /// WebSocket 복구 등에서 공유할 토큰 공급원, 고정 인증이면 `None`
    pub fn token_source(&self) -> Option<TokenSource> {
        self.tokens.clone()
    }

    fn build(
        base: &str,
        auth: HttpAuth,
        options: HttpOptions,
        clock: impl Clock + Clone + 'static,
        config: ClientConfig,
    ) -> Result<Self, ClientError> {
        if options.max_read_retries > 5 || options.min_request_interval > Duration::from_secs(60) {
            return Err(ClientError::InvalidRequest("invalid HTTP limits"));
        }
        let spacing = RateLimit::new(1, options.min_request_interval);
        let limits = options.published_rate_limits.then(Limits::default);
        let client = |auth| {
            let config = config.clone();
            HttpClient::builder(base, auth)
                .configure(move |http| {
                    #[cfg(test)]
                    let http = http.no_proxy();
                    http.tls_backend_preconfigured(config)
                        .timeout(Duration::from_secs(30))
                        .user_agent(concat!("kiwoom-client/", env!("CARGO_PKG_VERSION")))
                })
                .max_response_bytes(8 * 1024 * 1024)
                .status_from_body(status_from_body)
                .max_retries(options.max_read_retries)
                .clock(clock.clone())
                .rate_limit(&spacing)
                .build()
                .map_err(|_| ClientError::Transport)
        };
        let oauth = client(Auth::none())?;
        let (auth, tokens) = match auth {
            HttpAuth::Fixed(secret) => {
                let raw = secret.expose();
                let invalid = ClientError::InvalidRequest("invalid bearer token");
                if raw.trim().is_empty() || !valid_control_value(raw) {
                    return Err(invalid);
                }
                let token = raw.try_into().map_err(|_| invalid)?;
                (Auth::bearer(token), None)
            },
            HttpAuth::Source(source) => (source.clone().into(), Some(source)),
            HttpAuth::Credentials { request, expiry } => {
                request.validate()?;
                let request = new_request("/oauth2/token", "au10001", &request)?;
                let oauth = oauth.clone();
                let limits = limits.clone();
                let issue = move || {
                    let (oauth, limits, request) = (oauth.clone(), limits.clone(), request.clone());
                    async move {
                        let response = exchange(&oauth, limits.as_ref(), &request).await?;
                        decode_token(interpret(request.api_id, response)?.body)
                    }
                };
                let source = token_source(issue, expiry, clock.clone());
                (source.clone().into(), Some(source))
            },
        };
        Ok(Self {
            api: client(auth)?,
            oauth,
            limits,
            tokens,
        })
    }
}

#[async_trait]
impl Transport for HttpTransport {
    async fn execute(&self, request: HttpRequest) -> Result<HttpResponse, ClientError> {
        validate_dispatch(&request)?;
        let client = if request.api_id.starts_with("au") {
            &self.oauth
        } else {
            &self.api
        };
        exchange(client, self.limits.as_ref(), &request).await
    }
}

async fn exchange(
    client: &HttpClient,
    limits: Option<&Limits>,
    request: &HttpRequest,
) -> Result<HttpResponse, ClientError> {
    let resend = if read_only_pair(request.api_id, request.path) {
        Resend::EvenIfProcessed
    } else {
        Resend::Never
    };
    let mut post = client
        .post(request.path)
        .header("content-type", "application/json;charset=UTF-8")
        .header("api-id", request.api_id)
        .json(&request.body)
        .resend(resend);
    if let Some(key) = &request.continuation {
        post = post.header("cont-yn", "Y").header("next-key", key);
    }
    if let Some(limits) = limits {
        post = limits.apply(request.api_id, post);
    }

    let mut error_body = Value::Null;
    let response = post
        .send_with(|attempt| {
            if let Some(headers) = attempt.headers() {
                validate_headers(headers, request.api_id).ok()?;
            }
            error_body = attempt
                .body()
                .and_then(|bytes| serde_json::from_slice(bytes).ok())
                .unwrap_or_default();
            attempt.wait()
        })
        .await
        .map_err(|error| match error {
            Error::Token(_) | Error::SignInRequired(_) | Error::SignInChanged => {
                ClientError::Protocol("token acquisition failed")
            },
            _ => ClientError::Transport,
        })?;
    validate_headers(response.headers(), request.api_id)?;
    decode_response(response, error_body).await
}

async fn decode_response(
    response: Response,
    error_body: Value,
) -> Result<HttpResponse, ClientError> {
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .filter_map(|(name, value)| Some((name.to_string(), value.to_str().ok()?.to_owned())))
        .collect();

    // kelson의 본문 제한을 거치지 않는 이벤트 스트림은 수집하지 않고 거부
    let streaming = response
        .headers()
        .get(header::CONTENT_TYPE)
        .is_some_and(|value| {
            value
                .as_bytes()
                .split(|&b| b == b';')
                .next()
                .is_some_and(|mime| mime.trim_ascii().eq_ignore_ascii_case(b"text/event-stream"))
        });
    let body = match status {
        200..=299 if streaming => return Err(ClientError::Protocol("unexpected event stream")),
        200..=299 => {
            let bytes = response.bytes().await.map_err(|_| ClientError::Transport)?;
            serde_json::from_slice(&bytes)
                .map_err(|_| ClientError::Protocol("invalid JSON response"))?
        },
        400..=599 => error_body,
        _ => Value::Null,
    };
    Ok(HttpResponse {
        status,
        headers,
        body,
    })
}

#[cfg(test)]
mod tests;
