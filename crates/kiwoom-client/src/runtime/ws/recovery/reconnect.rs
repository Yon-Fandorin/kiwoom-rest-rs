//! 새 세션에 확인된 구독을 다시 등록하는 복구 시도

use kelson_http_client::{Token, TokenSource};
use kiwoom_domain::ws::request::WsRequest;
use tokio::{time, time::Instant};

use super::{
    super::session::WsSession,
    ConditionReplaySnapshot, GapReason, WsRecovery, WsTransportFactory,
    configuration::{ConditionSubscription, ConfirmedConfiguration},
};
use crate::{ClientError, Secret, runtime::auth::token_rejected};

impl<F: WsTransportFactory> WsRecovery<F> {
    /// 전송 실패 시에만 새 세션에서 안전한 읽기 전용 작업을 재시도
    ///
    /// 프로토콜·API 거부 또는 전체 기한 도달 시 복구 중단
    /// 연결 전에 토큰을 확인하고 연결 중 만료에 대비해 LOGIN 직전에 다시 확인
    ///
    /// # Errors
    ///
    /// - 종료된 상태이거나 공백 기록·연결 세대 한도에 도달하거나 전체 기한을 계산할 수 없으면 거부
    /// - 기한과 시도 횟수 안에 토큰 획득, 연결, 로그인, 모든 구독의 재등록과 성공 응답 확인을
    ///   마치지 못하면 오류 반환
    pub async fn recover(&mut self) -> Result<(), ClientError> {
        if self.shutdown {
            return Err(ClientError::Protocol("WebSocket recovery is shut down"));
        }
        if self.session.is_some() {
            return Ok(());
        }

        self.begin(GapReason::Recovery)?;
        self.condition_snapshots.clear();
        let deadline = Instant::now().checked_add(self.options.deadline).ok_or(
            ClientError::InvalidRequest("WebSocket recovery deadline overflow"),
        )?;

        let mut result = Err(ClientError::Transport);
        for attempt in 0..self.options.max_attempts {
            if attempt > 0 {
                self.begin(GapReason::Recovery)?;
            }
            self.generation = self
                .generation
                .checked_add(1)
                .ok_or(ClientError::Protocol("WebSocket generation exhausted"))?;
            if let Some(pending) = &mut self.pending {
                pending.generation = self.generation;
            }

            let operation = async {
                if attempt > 0 {
                    time::sleep(self.options.backoff).await;
                }
                // 대기와 전체 기한이 함께 끝나면 timeout_at이 내부 작업을 먼저 폴링할 수 있음
                check_deadline(deadline)?;
                login_token(&self.tokens).await?;
                check_deadline(deadline)?;
                let transport = self.factory.connect().await?;
                let mut session = WsSession::new(transport, self.session_options.clone())?;
                check_deadline(deadline)?;
                let token = login_token(&self.tokens).await?;
                check_deadline(deadline)?;
                let secret = Secret::new(token.access_token.expose_secret().to_owned());
                session.login(&secret).await.inspect_err(|error| {
                    if token_rejected(error) {
                        token.reject();
                    }
                })?;

                for (group, entries) in self.configuration.feed_groups() {
                    let request = ConfirmedConfiguration::replay_request(group, entries)?;
                    check_deadline(deadline)?;
                    let reply = session.call(&request).await?;
                    ConfirmedConfiguration::confirmed_ack(&reply)?;
                }

                let mut snapshots = Vec::new();
                for ((_, seq), subscription) in self.configuration.condition_subscriptions() {
                    check_deadline(deadline)?;
                    let (api_id, raw) = match subscription {
                        ConditionSubscription::Domestic(request) => {
                            let reply = session.call(request).await?;
                            ConfirmedConfiguration::condition_ack(&reply, seq)?;
                            (request.api_id(), reply.raw)
                        },
                        ConditionSubscription::Us(request) => {
                            let reply = session.call(request).await?;
                            ConfirmedConfiguration::condition_ack(&reply, seq)?;
                            (request.api_id(), reply.raw)
                        },
                    };
                    snapshots.push(ConditionReplaySnapshot {
                        generation: self.generation,
                        api_id,
                        requested_seq: seq.clone(),
                        raw,
                    });
                }
                check_deadline(deadline)?;
                Ok((session, snapshots))
            };

            match time::timeout_at(deadline, operation).await {
                Ok(Ok((session, snapshots))) => {
                    self.condition_snapshots = snapshots;
                    self.finish_success(session);
                    return Ok(());
                },
                Ok(Err(error)) => {
                    let retry = matches!(error, ClientError::Transport);
                    result = Err(error);
                    self.finish_failure();
                    if !retry || Instant::now() >= deadline {
                        break;
                    }
                },
                Err(_) => {
                    result = Err(ClientError::Transport);
                    self.finish_failure();
                    break;
                },
            }
        }

        result
    }
}

async fn login_token(tokens: &TokenSource) -> Result<Token, ClientError> {
    tokens
        .token()
        .await
        .map_err(|_| ClientError::Protocol("token acquisition failed"))
}

fn check_deadline(deadline: Instant) -> Result<(), ClientError> {
    if Instant::now() >= deadline {
        return Err(ClientError::Transport);
    }
    Ok(())
}
