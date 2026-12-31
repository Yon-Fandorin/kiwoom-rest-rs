//! 단일 소유자가 관리하는 타입 기반 WebSocket 세션
//!
//! 요청 송신부터 응답 처리까지 하나의 기한 적용
//! 입출력 작업이 실패하면 세션 무효화

mod options;
mod port;

use std::{collections::VecDeque, fmt};

use kiwoom_core::{ClientError, Secret};
pub use kiwoom_domain::ws::request::WsRequest;
pub use options::SessionOptions;
pub use port::WsTransport;
use serde_json::Value;
use tokio::{time, time::Instant};

use crate::domain::ws::{conditions, realtime};

/// 같은 응답의 typed 뷰, 원본 JSON과 성공 확인 여부
///
/// `Debug` 출력에 계좌번호와 거래 내역이 포함될 수 있으므로 로그에 남길 때 주의
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct WsReply<R> {
    /// 같은 원본에서 디코딩한 응답
    pub typed: R,

    /// 알 수 없는 필드까지 보존한 JSON
    pub raw: Value,

    /// 선택 사항인 증권사 성공 코드가 없으면 `false`
    pub acknowledged: bool,
}

/// 한 번에 한 작업을 수행하며 취소·실패 이후 재연결을 요구하는 세션
pub struct WsSession<T> {
    transport: T,
    options: SessionOptions,
    authenticated: bool,
    usable: bool,
    pending: VecDeque<Value>,
}

impl<T> fmt::Debug for WsSession<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("WsSession")
            .field("options", &self.options)
            .field("authenticated", &self.authenticated)
            .field("usable", &self.usable)
            .finish_non_exhaustive()
    }
}

impl<T: WsTransport> WsSession<T> {
    /// 한도를 검증한 뒤 주입된 전송 객체로 미인증 세션 구성
    ///
    /// # Errors
    ///
    /// 시간 제한이나 크기·개수 한도가 0이거나 현재 시각에 제한 시간을 더할 수 없으면 거부
    pub fn new(transport: T, options: SessionOptions) -> Result<Self, ClientError> {
        if options.timeout.is_zero()
            || options.max_frame_bytes == 0
            || options.max_pending_events == 0
            || options.max_interleaved_frames == 0
            || Instant::now().checked_add(options.timeout).is_none()
        {
            return Err(ClientError::InvalidRequest("invalid WebSocket limits"));
        }
        Ok(Self {
            transport,
            options,
            authenticated: false,
            usable: true,
            pending: VecDeque::new(),
        })
    }

    /// 인증을 마치고 재사용할 수 있는 세션인지 여부
    pub fn is_authenticated(&self) -> bool {
        self.authenticated && self.usable
    }

    /// 실패·취소·종료로 새 전송 객체가 필요한지 여부
    pub fn requires_reconnect(&self) -> bool {
        !self.usable
    }

    /// LOGIN 성공 코드 확인
    ///
    /// 같은 전송 객체에서 인증을 다시 시작하지 않음
    ///
    /// # Errors
    ///
    /// - 이미 인증했거나 재연결이 필요한 세션, 비었거나 공백뿐인 토큰은 거부
    /// - 송수신 실패, 시간·프레임·대기열 한도 초과, 응답 형식 오류 또는 브로커 거절 시 오류 반환
    /// - LOGIN 응답에 정수 0인 `return_code`가 없어도 거부
    pub async fn login(&mut self, token: &Secret) -> Result<(), ClientError> {
        if !self.usable || self.authenticated {
            return Err(ClientError::Protocol(
                "new WebSocket transport required for LOGIN",
            ));
        }
        if token.expose().trim().is_empty() {
            return Err(ClientError::InvalidRequest("empty WebSocket token"));
        }
        self.pending.clear();
        // 작업 취소 후 상태를 알 수 없는 세션의 재사용을 막기 위해 먼저 무효화
        self.usable = false;
        let timeout = self.options.timeout;
        let result = time::timeout(timeout, async {
            self.send_value(&serde_json::json!({"trnm":"LOGIN","token":token.expose()}))
                .await?;
            let response = self.wait_for(&["LOGIN"], None).await?;
            if response.get("return_code").and_then(Value::as_i64) != Some(0) {
                return Err(ClientError::Protocol("invalid LOGIN acknowledgement"));
            }
            Ok(())
        })
        .await
        .unwrap_or(Err(ClientError::Transport));
        if result.is_ok() {
            self.usable = true;
            self.authenticated = true;
        } else {
            self.invalidate();
        }
        result
    }

    /// 요청을 전송한 뒤 서비스와 순번·그룹 번호에 맞는 응답 대기
    ///
    /// `timeout`은 송신부터 응답 처리까지 적용하며 요청 검증과 첫 JSON 직렬화는 제외
    /// 요청과 응답 양쪽에 있는 `seq`와 `grp_no`만 비교
    /// 순번이 다르면 대기열에 보관하고 그룹 번호가 다르면 세션 무효화
    /// 순번이나 그룹 번호가 생략되면 요청과 응답의 정확한 대응을 보장할 수 없음
    /// 직렬화 후 프레임 크기 초과로 전송을 거부해도 세션 무효화
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 미지원 API이거나 요청 검증·직렬화에 실패하면 거부
    /// - 송수신 실패, 시간·프레임·대기열 한도 초과, 브로커 거절, 그룹 번호 불일치 또는 응답 해석
    ///   실패 시 오류 반환
    pub async fn call<Q: WsRequest>(
        &mut self,
        request: &Q,
    ) -> Result<WsReply<Q::Response>, ClientError> {
        if !self.is_authenticated() {
            return Err(ClientError::Protocol("WebSocket LOGIN/reconnect required"));
        }
        request.validate()?;
        if !conditions::CONTRACT_IDS.contains(&request.api_id())
            && !realtime::CONTRACT_IDS.contains(&request.api_id())
        {
            return Err(ClientError::UnsupportedApi);
        }
        let wire = serde_json::to_value(request)
            .map_err(|_| ClientError::InvalidRequest("WebSocket serialization failed"))?;
        // 작업 취소 후 상태를 알 수 없는 세션의 재사용을 막기 위해 먼저 무효화
        self.usable = false;
        let timeout = self.options.timeout;
        let result = time::timeout(timeout, async {
            self.send_value(&wire).await?;
            let raw = self
                .wait_for(request.expected_services(), wire.get("seq"))
                .await?;
            if wire
                .get("grp_no")
                .zip(raw.get("grp_no"))
                .is_some_and(|(expected, actual)| expected != actual)
            {
                return Err(ClientError::Protocol(
                    "subscription acknowledgement group mismatch",
                ));
            }
            let typed = serde_json::from_value(raw.clone())
                .map_err(|_| ClientError::Protocol("typed WebSocket response decode failed"))?;
            // 응답을 디코딩해도 결과 코드가 없으면 성공으로 간주하지 않음
            let acknowledged = raw.get("return_code").and_then(Value::as_i64) == Some(0);
            Ok(WsReply {
                typed,
                raw,
                acknowledged,
            })
        })
        .await
        .unwrap_or(Err(ClientError::Transport));
        if result.is_err() {
            self.invalidate();
        } else {
            self.usable = true;
        }
        result
    }

    /// 인증된 세션의 대기 이벤트를 수신 순서로 반환
    pub fn pop_pending(&mut self) -> Option<Value> {
        if !self.is_authenticated() {
            return None;
        }
        self.pending.pop_front()
    }

    /// 대기 이벤트 또는 새 이벤트 반환
    ///
    /// 수신 작업 전체에 기한 적용
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 수신·PING 회신에 실패하거나 시간·프레임 한도를 넘으면 오류 반환
    /// - 메시지 형식이 잘못됐거나 브로커가 오류 코드를 보낸 경우에도 오류 반환
    pub async fn next_event(&mut self) -> Result<Value, ClientError> {
        if !self.is_authenticated() {
            return Err(ClientError::Protocol("WebSocket LOGIN/reconnect required"));
        }
        if let Some(e) = self.pending.pop_front() {
            return Ok(e);
        }
        // 작업 취소 후 상태를 알 수 없는 세션의 재사용을 막기 위해 먼저 무효화
        self.usable = false;
        let timeout = self.options.timeout;
        let result = time::timeout(timeout, async {
            for _ in 0..self.options.max_interleaved_frames {
                if let Some(e) = self.receive_one().await? {
                    return Ok(e);
                }
            }
            Err(ClientError::Protocol(
                "WebSocket control frame limit reached",
            ))
        })
        .await
        .unwrap_or(Err(ClientError::Transport));
        if result.is_err() {
            self.invalidate();
        } else {
            self.usable = true;
        }
        result
    }

    /// 종료 실패·시간 초과·취소 후 재사용을 막기 위해 종료 전에 세션 무효화
    ///
    /// # Errors
    ///
    /// 전송 계층에서 연결 종료에 실패하거나 제한 시간이 지나면 오류 반환
    pub async fn close(&mut self) -> Result<(), ClientError> {
        self.invalidate();
        time::timeout(self.options.timeout, self.transport.close())
            .await
            .map_err(|_| ClientError::Transport)?
    }

    fn invalidate(&mut self) {
        self.usable = false;
        self.authenticated = false;
        self.pending.clear();
    }

    async fn send_value(&mut self, v: &Value) -> Result<(), ClientError> {
        let text = v.to_string();
        if text.len() > self.options.max_frame_bytes {
            return Err(ClientError::InvalidRequest("WebSocket frame too large"));
        }
        self.transport.send(text).await
    }

    async fn receive_one(&mut self) -> Result<Option<Value>, ClientError> {
        let text = self.transport.receive().await?;
        if text.len() > self.options.max_frame_bytes {
            return Err(ClientError::Protocol("WebSocket frame too large"));
        }
        let v: Value = serde_json::from_str(&text)
            .map_err(|_| ClientError::Protocol("invalid WebSocket JSON"))?;
        let service = v
            .get("trnm")
            .and_then(Value::as_str)
            .ok_or(ClientError::Protocol("missing WebSocket service"))?;
        // JSON PING은 결과 코드 검사 없이 서버에 되돌려 보내고 호출자에게 전달하지 않음
        // 그 외 프레임은 결과 코드가 있으면 검증
        if service == "PING" {
            self.send_value(&v).await?;
            return Ok(None);
        }
        if let Some(value) = v.get("return_code") {
            let code = value
                .as_i64()
                .ok_or(ClientError::Protocol("invalid WebSocket return_code"))?;
            if code != 0 {
                return Err(ClientError::api(code, v["return_msg"].as_str()));
            }
        }
        Ok(Some(v))
    }

    async fn wait_for(
        &mut self,
        services: &[&str],
        seq: Option<&Value>,
    ) -> Result<Value, ClientError> {
        for _ in 0..self.options.max_interleaved_frames {
            if let Some(v) = self.receive_one().await? {
                let same_service = services.contains(&v["trnm"].as_str().unwrap_or(""));
                let same_seq = seq
                    .zip(v.get("seq"))
                    .is_none_or(|(expected, actual)| expected == actual);
                if same_service && same_seq {
                    return Ok(v);
                }
                if self.pending.len() >= self.options.max_pending_events {
                    return Err(ClientError::Protocol(
                        "WebSocket event buffer full; recovery required",
                    ));
                }
                self.pending.push_back(v);
            }
        }
        Err(ClientError::Protocol(
            "WebSocket response frame limit reached",
        ))
    }
}
