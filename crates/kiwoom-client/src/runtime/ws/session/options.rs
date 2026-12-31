//! 세션 작업의 기한과 크기 한도

use std::time::Duration;

/// 세션 작업별 기한과 프레임·대기 이벤트 한도
#[derive(Debug, Clone)]
pub struct SessionOptions {
    /// 현재 시각에 더할 수 있는 작업별 제한 시간
    ///
    /// `WsSession::call`에서는 송신부터 PING 회신과 응답 처리까지 적용
    /// 요청 검증과 첫 JSON 직렬화에 걸린 시간은 제외
    pub timeout: Duration,

    /// 직렬화된 요청과 받은 텍스트 프레임의 최대 바이트 수
    pub max_frame_bytes: usize,

    /// 다른 응답을 기다리는 동안 보관할 이벤트의 최대 개수
    pub max_pending_events: usize,

    /// 응답·이벤트를 기다리며 처리할 텍스트 메시지의 최대 개수
    ///
    /// JSON PING은 포함하되 프로토콜 Ping/Pong은 제외
    /// 프로토콜 제어 프레임만 계속 오면 `timeout`으로 수신 종료
    pub max_interleaved_frames: usize,
}

impl Default for SessionOptions {
    fn default() -> Self {
        Self {
            timeout: Duration::from_secs(30),
            max_frame_bytes: 8 * 1024 * 1024,
            max_pending_events: 200,
            max_interleaved_frames: 1000,
        }
    }
}
