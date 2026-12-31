//! 복구가 주입받는 연결 포트

use async_trait::async_trait;

use super::super::session::WsTransport;
use crate::ClientError;

/// 복구 시도마다 새 연결을 제공하는 주입 포트
#[async_trait]
pub trait WsTransportFactory: Send {
    /// 팩토리가 생성하는 세션 전송 타입
    type Transport: WsTransport;

    /// 호출할 때마다 새 전송 객체 생성
    ///
    /// 증권사·네트워크 연결을 암묵적으로 설정하지 않음
    ///
    /// # Errors
    ///
    /// 팩토리가 새 연결을 준비하지 못하면 오류 반환
    async fn connect(&mut self) -> Result<Self::Transport, ClientError>;
}
