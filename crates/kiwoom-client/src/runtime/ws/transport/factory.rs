//! 복구 시도마다 새 WebSocket 연결을 여는 팩토리

use std::time::Duration;

use async_trait::async_trait;
use kiwoom_core::{ClientError, Environment};

use super::{super::recovery::WsTransportFactory, WebSocketTransport, validate_limits};

/// 생성 시에는 네트워크에 연결하지 않는 팩토리
///
/// `connect`를 명시적으로 호출하면 검증된 고정 증권사 엔드포인트에 연결
#[derive(Debug)]
pub struct WebSocketFactory {
    environment: Environment,
    max_frame_bytes: usize,
    timeout: Duration,
}

impl WebSocketFactory {
    /// 연결 환경을 지정하고 크기와 기한을 검증해 네트워크 연결 없이 팩토리 생성
    ///
    /// `max_frame_bytes`는 `SessionOptions::max_frame_bytes` 이상으로 설정 필요
    /// 더 작으면 재등록 크기 검사를 통과한 구독 그룹도 재연결 때 전송하지 못할 수 있음
    ///
    /// # Errors
    ///
    /// 프레임 크기나 기한이 0이거나 기한을 시계에 더할 수 없으면 오류
    pub fn with_explicit_network_opt_in(
        environment: Environment,
        max_frame_bytes: usize,
        timeout: Duration,
    ) -> Result<Self, ClientError> {
        validate_limits(max_frame_bytes, timeout)?;
        Ok(Self {
            environment,
            max_frame_bytes,
            timeout,
        })
    }
}

#[async_trait]
impl WsTransportFactory for WebSocketFactory {
    type Transport = WebSocketTransport;

    async fn connect(&mut self) -> Result<Self::Transport, ClientError> {
        WebSocketTransport::connect_with_explicit_network_opt_in(
            self.environment,
            self.max_frame_bytes,
            self.timeout,
        )
        .await
    }
}
