//! 고정 증권사 도메인에 명시적으로 연결하고 메시지 크기를 제한하며 오류에 민감 정보를 담지 않는
//! WebSocket 전송

mod factory;

use std::{fmt, sync::Arc, time::Duration};

use async_trait::async_trait;
pub use factory::WebSocketFactory;
use kelson_websocket::{ClientStream, Connector, WebSocket, WebSocketError};
use kiwoom_core::{ClientError, Environment};
use rustls::ClientConfig;
use serde_json::Value;
use tokio::{time, time::Instant};

use super::session::WsTransport;
use crate::runtime::tls;

type Socket = WebSocket<ClientStream>;

/// 메시지 크기를 제한하는 실제 WebSocket 연결
///
/// 수신 중 프로토콜 Ping을 읽으면 자동으로 Pong 응답
/// 전송이 밀린 Pong은 다음 송수신이나 연결 종료 때 이어서 전송
///
/// [`send`](WsTransport::send), [`receive`](WsTransport::receive)와
/// [`close`](WsTransport::close)에는 자체 기한이 없어 직접 호출하는 쪽의 기한 필요
/// [`WsSession`](crate::ws::WsSession)은 작업 기한 적용
/// 송신 도중 기한 만료로 `send`를 취소한 연결은 재사용 불가
///
/// `tungstenite` 로그 대상의 `DEBUG`·`TRACE`는 종료 사유, 업그레이드 헤더와 LOGIN 토큰을 포함한
/// 메시지 원문을 남길 수 있음
pub struct WebSocketTransport {
    // 닫기가 연결을 가져가므로 닫은 뒤에는 비움
    socket: Option<Socket>,
}

impl fmt::Debug for WebSocketTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WebSocketTransport").finish_non_exhaustive()
    }
}

impl WebSocketTransport {
    /// 고정된 증권사 주소에 명시적으로 연결하며 연결 전체 기한과 메시지 크기 한도 적용
    ///
    /// # Errors
    ///
    /// 크기나 기한이 0이거나 기한을 시계에 더할 수 없으면 `InvalidRequest`, 기한 안에 DNS 조회,
    /// TCP 연결, TLS 협상과 업그레이드를 마치지 못하면 `Transport`, 인증서 등 영구 오류는
    /// `Protocol`
    pub async fn connect_with_explicit_network_opt_in(
        environment: Environment,
        max_frame_bytes: usize,
        timeout: Duration,
    ) -> Result<Self, ClientError> {
        let url = match environment {
            Environment::Production => "wss://api.kiwoom.com:10000/api/websocket",
            Environment::Sandbox => "wss://mockapi.kiwoom.com:10000/api/websocket",
        };
        Self::connect(url, max_frame_bytes, timeout).await
    }

    async fn connect(url: &str, max: usize, timeout: Duration) -> Result<Self, ClientError> {
        validate_limits(max, timeout)?;
        let opening = async { open(url, max, Arc::new(tls::client_config()?)).await };
        let socket = time::timeout(timeout, opening)
            .await
            .map_err(|_| ClientError::Transport)??;
        Ok(Self {
            socket: Some(socket),
        })
    }

    fn socket(&mut self) -> Result<&mut Socket, ClientError> {
        self.socket.as_mut().ok_or(ClientError::Transport)
    }
}

async fn open(url: &str, max: usize, config: Arc<ClientConfig>) -> Result<Socket, ClientError> {
    Connector::default()
        .max_message_size(max)
        .tls_config(config)
        .connect(url)
        .await
        .map_err(|error| {
            if error.is_transient() {
                ClientError::Transport
            } else {
                ClientError::Protocol("WebSocket connection rejected")
            }
        })
}

fn validate_limits(max_frame_bytes: usize, timeout: Duration) -> Result<(), ClientError> {
    if max_frame_bytes == 0 || timeout.is_zero() || Instant::now().checked_add(timeout).is_none() {
        return Err(ClientError::InvalidRequest("invalid socket limits"));
    }
    Ok(())
}

#[async_trait]
impl WsTransport for WebSocketTransport {
    async fn send(&mut self, text: String) -> Result<(), ClientError> {
        let value: Value = serde_json::from_str(&text)
            .map_err(|_| ClientError::InvalidRequest("invalid WebSocket JSON"))?;
        if !matches!(
            value.get("trnm").and_then(Value::as_str),
            Some(
                "LOGIN"
                    | "PING"
                    | "REG"
                    | "REMOVE"
                    | "CNSRLST"
                    | "CNSRREQ"
                    | "CNSRCLR"
                    | "GCNSRLST"
                    | "GCNSRREQ"
                    | "GCNSRCLR"
            )
        ) {
            return Err(ClientError::UnsupportedApi);
        }
        self.socket()?
            .send_text(text)
            .await
            .map_err(|error| match error {
                // 보내기 전의 로컬 거부라 재시도로 해결되지 않음
                WebSocketError::SendTooLarge => {
                    ClientError::InvalidRequest("WebSocket frame too large")
                },
                _ => ClientError::Transport,
            })
    }

    async fn receive(&mut self) -> Result<String, ClientError> {
        match self.socket()?.recv_text().await {
            Ok(Some(text)) => Ok(text),
            Err(WebSocketError::Binary) => {
                Err(ClientError::Protocol("unsupported binary WebSocket frame"))
            },
            Ok(None) | Err(_) => Err(ClientError::Transport),
        }
    }

    async fn close(&mut self) -> Result<(), ClientError> {
        let socket = self.socket.take().ok_or(ClientError::Transport)?;
        socket.close().await.map_err(|_| ClientError::Transport)
    }
}

#[cfg(test)]
mod tests;
