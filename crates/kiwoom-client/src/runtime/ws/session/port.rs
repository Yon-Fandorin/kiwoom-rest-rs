//! 세션과 전송 구현 사이의 텍스트 송수신 포트

use async_trait::async_trait;
use kiwoom_core::ClientError;

/// 세션에 주입할 WebSocket 연결의 텍스트 전송 계약
#[async_trait]
pub trait WsTransport: Send {
    /// 텍스트를 한 번 전송
    ///
    /// 오류에 민감한 원문을 담지 않음
    ///
    /// # Errors
    ///
    /// 전송 구현이 메시지를 거부하거나 연결에서 전송을 완료할 수 없으면 오류 반환
    async fn send(&mut self, text: String) -> Result<(), ClientError>;

    /// 다음 텍스트 메시지 수신
    ///
    /// # Errors
    ///
    /// 연결이 닫히거나 수신에 실패하거나 텍스트로 처리할 수 없는 메시지를 받으면 오류 반환
    async fn receive(&mut self) -> Result<String, ClientError>;

    /// 연결 종료 시도
    ///
    /// # Errors
    ///
    /// 전송 구현이 연결 종료에 실패하면 오류 반환
    async fn close(&mut self) -> Result<(), ClientError>;
}
