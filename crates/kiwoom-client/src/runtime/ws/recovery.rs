//! 호출자가 정해진 한도 안에서 확인 응답을 받은 실시간 구독을 복구
//!
//! 새 연결에서는 구독 설정만 복원
//! 유실된 이벤트 스트림·이력은 복원하지 않음

mod configuration;
mod options;
mod ports;
mod reconnect;
mod status;
mod subscriptions;

use std::fmt;

use configuration::ConfirmedConfiguration;
pub use options::RecoveryOptions;
pub use ports::WsTransportFactory;
use serde_json::Value;
pub use status::{ConditionReplaySnapshot, GapReason, RecoveryGap, RecoveryStatus};
use tokio::time::Instant;

use super::session::{SessionOptions, WsSession};
use crate::{ClientError, runtime::auth::TokenSource};

/// 확인된 구독만 새 세션에 재등록하며 미해결 공백을 보존하는 복구 소유자
pub struct WsRecovery<F: WsTransportFactory> {
    factory: F,
    tokens: TokenSource,
    session_options: SessionOptions,
    options: RecoveryOptions,
    session: Option<WsSession<F::Transport>>,
    configuration: ConfirmedConfiguration,
    condition_snapshots: Vec<ConditionReplaySnapshot>,
    generation: u64,
    confirmed_generation: Option<u64>,
    gaps: Vec<RecoveryGap>,
    pending: Option<RecoveryGap>,
    shutdown: bool,
}

impl<F: WsTransportFactory> fmt::Debug for WsRecovery<F> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WsRecovery")
            .field("generation", &self.generation)
            .field("shutdown", &self.shutdown)
            .finish_non_exhaustive()
    }
}

impl<F: WsTransportFactory> WsRecovery<F> {
    /// 연결을 열지 않고 세션과 복구 한도를 검증
    ///
    /// # Errors
    ///
    /// - 복구 시도·그룹·항목·공백 기록 한도, 전체 기한 또는 세션의 시간·크기·개수 한도가 0이면 거부
    /// - 현재 시각에 전체 기한, 재시도 대기 시간 또는 세션 제한 시간을 더할 수 없어도 거부
    pub fn new(
        factory: F,
        tokens: TokenSource,
        session_options: SessionOptions,
        options: RecoveryOptions,
    ) -> Result<Self, ClientError> {
        if options.max_attempts == 0
            || options.deadline.is_zero()
            || options.max_groups == 0
            || options.max_entries == 0
            || options.max_gap_markers == 0
            || session_options.timeout.is_zero()
            || session_options.max_frame_bytes == 0
            || session_options.max_pending_events == 0
            || session_options.max_interleaved_frames == 0
            || Instant::now().checked_add(options.deadline).is_none()
            || Instant::now().checked_add(options.backoff).is_none()
            || Instant::now()
                .checked_add(session_options.timeout)
                .is_none()
        {
            return Err(ClientError::InvalidRequest(
                "invalid WebSocket recovery limits",
            ));
        }
        Ok(Self {
            factory,
            tokens,
            session_options,
            options,
            session: None,
            configuration: ConfirmedConfiguration::default(),
            condition_snapshots: Vec::new(),
            generation: 0,
            confirmed_generation: None,
            gaps: Vec::new(),
            pending: None,
            shutdown: false,
        })
    }

    /// 현재 로컬 연결·확인된 설정·미해결 공백 반환
    pub fn status(&self) -> RecoveryStatus {
        RecoveryStatus {
            connected: self
                .session
                .as_ref()
                .is_some_and(WsSession::is_authenticated),
            shutdown: self.shutdown,
            confirmed_groups: self.configuration.group_count(),
            confirmed_entries: self.configuration.entry_count(),
            confirmed_conditions: self.configuration.condition_count(),
            confirmed_generation: self.confirmed_generation,
            unresolved_gaps: self
                .gaps
                .iter()
                .cloned()
                .chain(self.pending.iter().cloned())
                .collect(),
            history_verified_complete: false,
        }
    }

    /// 마지막으로 성공한 복구에서 새로 얻은 초기 검색 결과의 스냅샷
    ///
    /// 누락된 증분 이벤트를 재실행한 결과가 아님
    /// 세션이 없거나 연결 세대가 미확정이면 빈 목록 반환
    /// 조건검색 변경을 시작하면 기존 스냅샷 삭제
    pub fn condition_replay_snapshots(&self) -> &[ConditionReplaySnapshot] {
        if self.session.is_some() && self.confirmed_generation == Some(self.generation) {
            &self.condition_snapshots
        } else {
            &[]
        }
    }

    /// 현재 세션의 대기 이벤트를 수신 순서로 반환
    pub fn pop_pending(&mut self) -> Option<Value> {
        self.session.as_mut().and_then(WsSession::pop_pending)
    }

    /// 실패·취소 후 상태가 불확실한 연결을 재사용하지 않도록 수신 전에 세션 분리
    ///
    /// # Errors
    ///
    /// - 종료 후 또는 연결된 세션이 없을 때는 수신 거부
    /// - 공백 기록 한도에 도달하거나 세션의 이벤트 수신이 실패하면 오류 반환
    pub async fn next_event(&mut self) -> Result<Value, ClientError> {
        if self.session.is_none() {
            return Err(ClientError::Protocol("WebSocket recovery required"));
        }
        self.begin(GapReason::ReceiveUncertain)?;
        let mut session = self.session.take().ok_or(ClientError::Transport)?;
        match session.next_event().await {
            Ok(event) => {
                self.finish_success(session);
                Ok(event)
            },
            Err(error) => {
                self.finish_failure();
                Err(error)
            },
        }
    }

    /// 종료 실패·시간 초과·취소 시에도 로컬 종료 상태 유지
    /// 이미 종료된 상태에서 다시 호출하면 연결 종료를 재시도하지 않고 `Ok(())` 반환
    ///
    /// # Errors
    ///
    /// 남은 세션의 연결 종료가 실패하거나 제한 시간을 넘으면 오류 반환
    pub async fn shutdown(&mut self) -> Result<(), ClientError> {
        if self.shutdown {
            return Ok(());
        }
        self.finish_failure();
        self.shutdown = true;
        self.confirmed_generation = None;
        let session = self.session.take();
        if let Some(mut session) = session {
            session.close().await
        } else {
            Ok(())
        }
    }

    fn begin(&mut self, reason: GapReason) -> Result<(), ClientError> {
        if self.shutdown {
            return Err(ClientError::Protocol("WebSocket recovery is shut down"));
        }
        self.finish_failure();
        if self.gaps.len() >= self.options.max_gap_markers {
            return Err(ClientError::Protocol("WebSocket gap audit full"));
        }
        self.pending = Some(RecoveryGap {
            generation: self.generation,
            reason,
        });
        self.confirmed_generation = None;
        Ok(())
    }

    fn finish_success(&mut self, session: WsSession<F::Transport>) {
        self.session = Some(session);
        self.pending = None;
        self.confirmed_generation = Some(self.generation);
    }

    fn finish_failure(&mut self) {
        if let Some(pending) = self.pending.take() {
            self.gaps.push(pending);
        }
    }
}
