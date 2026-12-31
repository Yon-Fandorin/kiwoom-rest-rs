#![expect(
    clippy::unwrap_used,
    reason = "테스트에서만 호출하는 보조 함수와 모의 전송"
)]

use std::{
    collections::VecDeque,
    future,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    time::Duration,
};

use async_trait::async_trait;
use kelson_time::{Clock, testkit::FakeClock};
use kiwoom_client::{
    ClientError,
    auth::{Token, TokenSource},
    domain::common::UsExchange,
    ws::{
        GapReason, RecoveryGap, RecoveryOptions, SessionOptions, WsRecovery, WsTransport,
        WsTransportFactory,
        conditions::{Ka10173Request, Ka10174Request, Usa20290Request, Usa20291Request},
        realtime::RealtimeType,
        subscription::{
            RealtimeSubscription, RefreshMode, SubscriptionAction, SubscriptionEntry, UsInstrument,
        },
    },
};
use serde_json::{Value, json};
use tokio::{sync::Notify, time, time::Instant};

struct Mock {
    frames: VecDeque<(Duration, Value)>,
    sent: Arc<Mutex<Vec<Value>>>,
    dropped: Arc<AtomicUsize>,
    receive_gate: Option<(usize, Arc<Notify>)>,
    received: usize,
    refused_service: Option<&'static str>,
}

impl Drop for Mock {
    fn drop(&mut self) {
        self.dropped.fetch_add(1, Ordering::SeqCst);
    }
}

#[async_trait]
impl WsTransport for Mock {
    async fn send(&mut self, text: String) -> Result<(), ClientError> {
        let frame: Value = serde_json::from_str(&text).unwrap();
        // 실제 전송의 크기 한도 거부를 지정한 서비스에서 재현
        if self
            .refused_service
            .is_some_and(|service| frame["trnm"] == service)
        {
            return Err(ClientError::InvalidRequest("WebSocket frame too large"));
        }
        self.sent.lock().unwrap().push(frame);
        Ok(())
    }
    async fn receive(&mut self) -> Result<String, ClientError> {
        self.received += 1;
        if let Some((at, entered)) = &self.receive_gate
            && self.received == *at
        {
            entered.notify_one();
            return future::pending().await;
        }
        let (delay, value) = self.frames.pop_front().ok_or(ClientError::Transport)?;
        time::sleep(delay).await;
        Ok(value.to_string())
    }
    async fn close(&mut self) -> Result<(), ClientError> {
        time::sleep(Duration::from_millis(5)).await;
        Ok(())
    }
}

struct Factory {
    transports: VecDeque<Result<Mock, ClientError>>,
    calls: Arc<AtomicUsize>,
}

#[async_trait]
impl WsTransportFactory for Factory {
    type Transport = Mock;
    async fn connect(&mut self) -> Result<Mock, ClientError> {
        self.calls.fetch_add(1, Ordering::SeqCst);
        self.transports
            .pop_front()
            .unwrap_or(Err(ClientError::Transport))
    }
}

struct Tokens {
    delay: Duration,
    calls: Arc<AtomicUsize>,
}

impl Tokens {
    fn source(self) -> TokenSource {
        TokenSource::builder(move |_| {
            self.calls.fetch_add(1, Ordering::SeqCst);
            let delay = self.delay;
            async move {
                time::sleep(delay).await;
                Ok(Token::new("synthetic-token".try_into()?))
            }
        })
        .build()
    }
}

fn ack(service: &str) -> Value {
    json!({"trnm":service,"return_code":0})
}

fn mock(values: Vec<Value>) -> Mock {
    delayed(values.into_iter().map(|v| (Duration::ZERO, v)).collect())
}

fn delayed(frames: Vec<(Duration, Value)>) -> Mock {
    Mock {
        frames: frames.into(),
        sent: Arc::default(),
        dropped: Arc::default(),
        receive_gate: None,
        received: 0,
        refused_service: None,
    }
}

fn options() -> RecoveryOptions {
    RecoveryOptions {
        max_attempts: 2,
        deadline: Duration::from_millis(150),
        backoff: Duration::ZERO,
        ..Default::default()
    }
}

fn recovery(transports: Vec<Mock>) -> WsRecovery<Factory> {
    recovery_with_options(transports, options())
}

fn recovery_with_options(
    transports: Vec<Mock>,
    recovery_options: RecoveryOptions,
) -> WsRecovery<Factory> {
    recovery_with_limits(
        transports,
        recovery_options,
        SessionOptions {
            timeout: Duration::from_millis(50),
            ..Default::default()
        },
    )
}

fn recovery_with_limits(
    transports: Vec<Mock>,
    recovery_options: RecoveryOptions,
    session_options: SessionOptions,
) -> WsRecovery<Factory> {
    WsRecovery::new(
        Factory {
            transports: transports.into_iter().map(Ok).collect(),
            calls: Arc::default(),
        },
        Tokens {
            delay: Duration::ZERO,
            calls: Arc::default(),
        }
        .source(),
        session_options,
        recovery_options,
    )
    .unwrap()
}

fn subscription(
    action: SubscriptionAction,
    mode: RefreshMode,
    group: &str,
    symbol: &str,
) -> RealtimeSubscription {
    RealtimeSubscription::new(
        action,
        group,
        mode,
        vec![SubscriptionEntry::domestic(RealtimeType::StockExecution, Some(symbol)).unwrap()],
    )
    .unwrap()
}

fn reg(symbol: &str) -> RealtimeSubscription {
    subscription(
        SubscriptionAction::Register,
        RefreshMode::KeepGroup,
        "1",
        symbol,
    )
}

// 확정된 구독만 재등록
// PING 처리와 연결 공백 기록 유지
#[tokio::test]
async fn confirmed_replay_ping_interleaving_and_gap_remain() {
    let first = mock(vec![
        ack("LOGIN"),
        json!({"trnm":"PING","nonce":"n"}),
        json!({"trnm":"REAL","data":[]}),
        ack("REG"),
    ]);
    let old_log = first.sent.clone();
    let old_dropped = first.dropped.clone();
    let second = mock(vec![
        ack("LOGIN"),
        json!({"trnm":"REAL","data":[]}),
        ack("REG"),
    ]);
    let replay_log = second.sent.clone();
    let mut r = recovery(vec![first, second]);
    r.recover().await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    assert_eq!(r.pop_pending().unwrap()["trnm"], "REAL");
    assert_eq!(old_log.lock().unwrap()[2]["trnm"], "PING");
    assert!(r.next_event().await.is_err());
    assert!(!r.status().connected);
    assert_eq!(old_dropped.load(Ordering::SeqCst), 1);
    r.recover().await.unwrap();
    let status = r.status();
    assert!(status.connected);
    assert_eq!(status.confirmed_generation, Some(2));
    assert_eq!(status.unresolved_gaps.len(), 1);
    assert!(!status.history_verified_complete);
    {
        let log = replay_log.lock().unwrap();
        assert_eq!(log.len(), 2);
        assert_eq!(log[0]["trnm"], "LOGIN");
        assert_eq!(log[1]["refresh"], "0");
    }
    assert_eq!(r.next_event().await.unwrap()["trnm"], "REAL");
    r.recover().await.unwrap(); // 이미 연결된 상태라서 중복 재등록하지 않음
    assert_eq!(replay_log.lock().unwrap().len(), 2);
}

// 개별 REG가 작아도 그룹 전체를 한 프레임으로 복구할 수 없으면 전송 전에 거부
#[tokio::test(start_paused = true)]
async fn subscription_requires_one_replay_frame_per_group_before_sending() {
    let first = reg("005930");
    let second = reg("000660");
    let replay = json!({"trnm":"REG","grp_no":"1","refresh":"0","data":[
        {"item":["005930"],"type":["0B"]}, {"item":["000660"],"type":["0B"]}
    ]});
    let size = replay.to_string().len();
    assert!(serde_json::to_vec(&first).unwrap().len() < size);
    assert!(serde_json::to_vec(&second).unwrap().len() < size);

    for limit in [size - 1, size] {
        let mut frames = vec![ack("LOGIN"), ack("REG")];
        if limit == size {
            frames.push(ack("REG"));
        }
        let initial = mock(frames);
        let sent = initial.sent.clone();
        let fresh = mock(vec![ack("LOGIN"), ack("REG")]);
        let replay_log = fresh.sent.clone();
        let mut r = recovery_with_limits(
            vec![initial, fresh],
            options(),
            SessionOptions {
                max_frame_bytes: limit,
                ..Default::default()
            },
        );
        r.recover().await.unwrap();
        r.subscribe(&first).await.unwrap();
        let result = r.subscribe(&second).await;
        let entries = if limit < size {
            assert!(
                matches!(
                    result,
                    Err(ClientError::InvalidRequest("WebSocket frame too large"))
                ),
                "한도 {limit}"
            );
            1
        } else {
            assert!(result.is_ok(), "한도 {limit}");
            2
        };
        assert_eq!(sent.lock().unwrap().len(), 1 + entries, "한도 {limit}");
        assert!(r.status().connected, "한도 {limit}");
        assert_eq!(r.status().confirmed_entries, entries, "한도 {limit}");
        assert!(r.status().unresolved_gaps.is_empty(), "한도 {limit}");

        assert!(r.next_event().await.is_err(), "한도 {limit}");
        assert!(r.recover().await.is_ok(), "한도 {limit}");
        let log = replay_log.lock().unwrap();
        assert_eq!(log.len(), 2, "한도 {limit}");
        let mut expected = replay.clone();
        expected["data"].as_array_mut().unwrap().truncate(entries);
        assert_eq!(log[1], expected, "한도 {limit}");
    }
}

// 마지막 항목의 REMOVE가 REG보다 커서 한도를 넘으면 연결과 대기 이벤트, 공백 기록 유지
#[tokio::test(start_paused = true)]
async fn oversized_last_removal_preserves_session_and_pending_event() {
    let register = reg("005930");
    let remove = subscription(
        SubscriptionAction::Remove,
        RefreshMode::KeepGroup,
        "1",
        "005930",
    );
    let limit = serde_json::to_vec(&register).unwrap().len();
    let event = json!({"trnm":"REAL","data":[]});
    let socket = mock(vec![ack("LOGIN"), event.clone(), ack("REG")]);
    let sent = socket.sent.clone();
    let mut r = recovery_with_limits(
        vec![socket],
        options(),
        SessionOptions {
            max_frame_bytes: limit,
            ..Default::default()
        },
    );
    r.recover().await.unwrap();
    r.subscribe(&register).await.unwrap();
    let before = r.status();

    assert!(matches!(
        r.subscribe(&remove).await,
        Err(ClientError::InvalidRequest("WebSocket frame too large"))
    ));
    let after = r.status();
    assert!(after.connected);
    assert_eq!(after.confirmed_generation, before.confirmed_generation);
    assert_eq!(after.confirmed_entries, 1);
    assert_eq!(after.unresolved_gaps, before.unresolved_gaps);
    assert_eq!(sent.lock().unwrap().len(), 2);
    assert_eq!(r.pop_pending(), Some(event));
}

// 그룹을 교체한 뒤 마지막 항목까지 제거하면 재연결 시 LOGIN만 전송
#[tokio::test]
async fn acknowledged_replacement_and_removal_leave_no_group_to_replay() {
    let first = mock(vec![
        ack("LOGIN"),
        ack("REG"),
        ack("REG"),
        ack("REG"),
        ack("REMOVE"),
    ]);
    let second = mock(vec![ack("LOGIN"), ack("REG")]);
    let log = second.sent.clone();
    let mut r = recovery(vec![first, second]);
    r.recover().await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    assert_eq!(r.status().confirmed_entries, 1);
    r.subscribe(&subscription(
        SubscriptionAction::Register,
        RefreshMode::ReplaceGroup,
        "1",
        "000660",
    ))
    .await
    .unwrap();
    r.subscribe(&subscription(
        SubscriptionAction::Remove,
        RefreshMode::KeepGroup,
        "1",
        "000660",
    ))
    .await
    .unwrap();
    assert_eq!(r.status().confirmed_groups, 0);
    assert!(r.next_event().await.is_err());
    r.recover().await.unwrap();
    assert_eq!(log.lock().unwrap().len(), 1); // 확정된 구독이 없어 LOGIN만 전송
}

// 교체·제거 요청을 보낸 뒤 확인 응답 없이 연결이 끊기면 기존 종목만 재등록
#[tokio::test]
async fn missing_replacement_or_removal_ack_replays_only_the_original_symbol() {
    for (action, mode, symbol, service) in [
        (
            SubscriptionAction::Register,
            RefreshMode::ReplaceGroup,
            "000660",
            "REG",
        ),
        (
            SubscriptionAction::Remove,
            RefreshMode::KeepGroup,
            "005930",
            "REMOVE",
        ),
    ] {
        let first = mock(vec![ack("LOGIN"), ack("REG")]);
        let sent = first.sent.clone();
        let second = mock(vec![ack("LOGIN"), ack("REG")]);
        let replay = second.sent.clone();
        let mut r = recovery(vec![first, second]);
        r.recover().await.unwrap();
        r.subscribe(&reg("005930")).await.unwrap();

        let change = subscription(action, mode, "1", symbol);
        assert!(
            matches!(r.subscribe(&change).await, Err(ClientError::Transport)),
            "{service}"
        );
        assert_eq!(sent.lock().unwrap()[2]["trnm"], service, "{service}");
        assert_eq!(r.status().confirmed_entries, 1, "{service}");

        r.recover().await.unwrap();
        let frames = replay.lock().unwrap();
        assert_eq!(frames.len(), 2, "{service}");
        assert_eq!(frames[1]["trnm"], "REG", "{service}");
        assert_eq!(frames[1]["data"][0]["item"], json!(["005930"]), "{service}");
        assert_eq!(frames[1]["data"].as_array().unwrap().len(), 1, "{service}");
    }
}

// 추가나 제거가 불확실하면 마지막으로 확정된 구독 구성 유지
#[tokio::test]
async fn uncertain_addition_and_removal_keep_last_confirmed_configuration() {
    for action in [SubscriptionAction::Register, SubscriptionAction::Remove] {
        let first = mock(vec![
            ack("LOGIN"),
            ack("REG"),
            json!({"trnm":match action{SubscriptionAction::Register=>"REG",SubscriptionAction::Remove=>"REMOVE"}}),
        ]);
        let second = mock(vec![ack("LOGIN"), ack("REG")]);
        let log = second.sent.clone();
        let mut r = recovery(vec![first, second]);
        r.recover().await.unwrap();
        r.subscribe(&reg("005930")).await.unwrap();
        let symbol = match action {
            SubscriptionAction::Register => "000660",
            SubscriptionAction::Remove => "005930",
        };
        assert!(
            r.subscribe(&subscription(action, RefreshMode::KeepGroup, "1", symbol))
                .await
                .is_err(),
            "{action:?}"
        );
        assert_eq!(r.status().confirmed_entries, 1, "{action:?}");
        assert!(!r.status().connected, "{action:?}");
        r.recover().await.unwrap();
        assert_eq!(
            log.lock().unwrap()[1]["data"][0]["item"],
            json!(["005930"]),
            "{action:?}"
        );
        assert_eq!(
            r.status().unresolved_gaps.first().map(|gap| gap.reason),
            Some(GapReason::SubscriptionUncertain),
            "{action:?}"
        );
    }
}

// 구독 요청을 취소하면 연결 폐기
// 미확정 상태는 재등록하지 않음
#[tokio::test(start_paused = true)]
async fn canceled_subscription_drops_transport_and_never_replays_speculative_state() {
    let first = delayed(vec![
        (Duration::ZERO, ack("LOGIN")),
        (Duration::ZERO, ack("REG")),
        (Duration::from_secs(1), ack("REG")),
    ]);
    let dropped = first.dropped.clone();
    let second = mock(vec![ack("LOGIN"), ack("REG")]);
    let log = second.sent.clone();
    let mut r = recovery(vec![first, second]);
    r.recover().await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    assert!(
        time::timeout(Duration::from_millis(5), r.subscribe(&reg("000660")))
            .await
            .is_err()
    );
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
    assert!(!r.status().connected);
    assert_eq!(r.status().confirmed_generation, None);
    assert_eq!(r.status().unresolved_gaps.len(), 1);
    r.recover().await.unwrap();
    assert_eq!(log.lock().unwrap()[1]["data"].as_array().unwrap().len(), 1);
    assert_eq!(log.lock().unwrap()[1]["data"][0]["item"], json!(["005930"]));
    assert_eq!(r.status().unresolved_gaps.len(), 1);
}

// 수신을 취소하면 오래된 이벤트와 전송 연결을 함께 폐기
#[tokio::test(start_paused = true)]
async fn canceled_receive_drops_stale_events_and_transport() {
    let first = delayed(vec![
        (Duration::ZERO, ack("LOGIN")),
        (Duration::from_secs(1), json!({"trnm":"REAL","old":true})),
    ]);
    let dropped = first.dropped.clone();
    let second = mock(vec![ack("LOGIN"), json!({"trnm":"REAL","new":true})]);
    let mut r = recovery(vec![first, second]);
    r.recover().await.unwrap();
    assert!(
        time::timeout(Duration::from_millis(5), r.next_event())
            .await
            .is_err()
    );
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
    assert!(r.pop_pending().is_none());
    let status = r.status();
    assert!(!status.connected);
    assert_eq!(status.confirmed_generation, None);
    assert!(matches!(
        status.unresolved_gaps.as_slice(),
        [RecoveryGap {
            generation: 1,
            reason: GapReason::ReceiveUncertain,
            ..
        }]
    ));

    r.recover().await.unwrap();
    assert_eq!(r.status().unresolved_gaps, status.unresolved_gaps);
    let v = r.next_event().await.unwrap();
    assert_eq!(v["new"], true);
    assert!(v.get("old").is_none());
}

// 재등록 중 응답 수신에 실패하면 일부만 복구된 세션 폐기
// 다음 새 연결에서 한 번씩 재등록
#[tokio::test]
async fn failed_replay_drops_partial_session_and_replays_once_on_next_new_connection() {
    let first = mock(vec![ack("LOGIN"), ack("REG")]);
    let second = mock(vec![ack("LOGIN")]);
    let second_drop = second.dropped.clone();
    let third = mock(vec![ack("LOGIN"), ack("REG")]);
    let log = third.sent.clone();
    let mut r = recovery(vec![first, second, third]);
    r.recover().await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    assert!(r.next_event().await.is_err());
    r.recover().await.unwrap();
    assert_eq!(second_drop.load(Ordering::SeqCst), 1);
    assert_eq!(log.lock().unwrap().len(), 2);
    assert_eq!(r.status().confirmed_generation, Some(3));
}

// 재등록을 브로커가 거부하거나 확인 응답에 결과 코드가 없으면 재시도하거나 확정하지 않음
#[tokio::test]
async fn replay_business_refusal_and_missing_ack_do_not_retry_or_confirm() {
    for reply in [json!({"trnm":"REG","return_code":7}), json!({"trnm":"REG"})] {
        let first = mock(vec![ack("LOGIN"), ack("REG")]);
        let second = mock(vec![ack("LOGIN"), reply.clone()]);
        let unused = mock(vec![ack("LOGIN"), ack("REG")]);
        let unused_log = unused.sent.clone();
        let mut r = recovery(vec![first, second, unused]);
        r.recover().await.unwrap();
        r.subscribe(&reg("005930")).await.unwrap();
        assert!(r.next_event().await.is_err(), "{reply}");
        assert!(r.recover().await.is_err(), "{reply}");
        assert!(!r.status().connected, "{reply}");
        assert_eq!(r.status().confirmed_generation, None, "{reply}");
        assert!(unused_log.lock().unwrap().is_empty(), "{reply}");
    }
}

// 재등록 REG의 전송 한도 거부는 새 연결로 재시도하지 않음
#[tokio::test]
async fn refused_replay_send_does_not_retry() {
    let first = mock(vec![ack("LOGIN"), ack("REG")]);
    let mut second = mock(vec![ack("LOGIN")]);
    second.refused_service = Some("REG");
    let unused = mock(vec![ack("LOGIN"), ack("REG")]);
    let unused_log = unused.sent.clone();
    let mut r = recovery(vec![first, second, unused]);
    r.recover().await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    assert!(r.next_event().await.is_err());
    assert!(matches!(
        r.recover().await,
        Err(ClientError::InvalidRequest("WebSocket frame too large"))
    ));
    assert!(unused_log.lock().unwrap().is_empty());
    assert!(!r.status().connected);
    assert_eq!(r.status().confirmed_entries, 1);
}

// 연결 실패 시 시도 횟수 제한
// 토큰 대기 중 전체 기한이 끝나면 연결 생략
#[tokio::test(start_paused = true)]
async fn factory_attempts_are_bounded_and_token_acquisition_respects_total_deadline() {
    let calls = Arc::new(AtomicUsize::new(0));
    let tokens = Arc::new(AtomicUsize::new(0));
    let mut r = WsRecovery::new(
        Factory {
            transports: VecDeque::new(),
            calls: calls.clone(),
        },
        Tokens {
            delay: Duration::ZERO,
            calls: tokens.clone(),
        }
        .source(),
        SessionOptions::default(),
        options(),
    )
    .unwrap();
    assert!(r.recover().await.is_err());
    assert_eq!(calls.load(Ordering::SeqCst), 2);
    // 새 연결도 거절되지 않은 토큰을 재사용
    assert_eq!(tokens.load(Ordering::SeqCst), 1);
    let opts = RecoveryOptions {
        deadline: Duration::from_millis(10),
        backoff: Duration::from_secs(1),
        ..options()
    };
    let mut r = WsRecovery::new(
        Factory {
            transports: VecDeque::new(),
            calls: calls.clone(),
        },
        Tokens {
            delay: Duration::from_secs(1),
            calls: tokens.clone(),
        }
        .source(),
        SessionOptions::default(),
        opts,
    )
    .unwrap();
    let started = Instant::now();
    assert!(r.recover().await.is_err());
    assert_eq!(started.elapsed(), Duration::from_millis(10));
    assert_eq!(tokens.load(Ordering::SeqCst), 2);
    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

// 연결 중 만료된 토큰은 LOGIN 전에 갱신하고 갱신 실패나 전체 기한 만료 시 연결 폐기
#[tokio::test(start_paused = true)]
async fn token_expiring_during_connect_is_renewed_within_recovery_deadline() {
    struct ExpiringFactory {
        clock: FakeClock,
        socket: Option<Mock>,
    }

    #[async_trait]
    impl WsTransportFactory for ExpiringFactory {
        type Transport = Mock;

        async fn connect(&mut self) -> Result<Mock, ClientError> {
            let delay = Duration::from_secs(60);
            time::sleep(delay).await;
            self.clock.advance(delay).unwrap();
            Ok(self.socket.take().unwrap())
        }
    }

    let deadline = Duration::from_secs(65);
    for (case, delay, renewed) in [
        ("갱신 성공", Duration::ZERO, true),
        ("갱신 거부", Duration::ZERO, false),
        ("기한 초과", Duration::from_secs(10), true),
    ] {
        let clock = FakeClock::new();
        let source = TokenSource::builder(move |_| async move {
            time::sleep(delay).await;
            if !renewed {
                return Err("synthetic failure".into());
            }
            Ok(Token::new("fresh".try_into()?))
        })
        .clock(clock.clone())
        .build();
        let mut old = Token::new("old".try_into().unwrap());
        old.expires_at = Some(clock.wall_time() + Duration::from_secs(60));
        source.replace(old).await.unwrap();
        let socket = mock(vec![ack("LOGIN")]);
        let dropped = socket.dropped.clone();
        let sent = socket.sent.clone();
        let mut r = WsRecovery::new(
            ExpiringFactory {
                clock,
                socket: Some(socket),
            },
            source,
            SessionOptions::default(),
            RecoveryOptions {
                deadline,
                ..options()
            },
        )
        .unwrap();

        let started = Instant::now();
        let result = r.recover().await;
        if !delay.is_zero() {
            assert!(matches!(result, Err(ClientError::Transport)), "{case}");
            assert_eq!(started.elapsed(), deadline, "{case}");
        } else if !renewed {
            assert!(
                matches!(
                    result,
                    Err(ClientError::Protocol("token acquisition failed"))
                ),
                "{case}"
            );
        } else {
            assert!(result.is_ok(), "{case}");
            assert_eq!(sent.lock().unwrap()[0]["token"], "fresh", "{case}");
            continue;
        }
        assert!(sent.lock().unwrap().is_empty(), "{case}");
        assert_eq!(dropped.load(Ordering::SeqCst), 1, "{case}");
        assert!(!r.status().connected, "{case}");
        assert_eq!(r.status().unresolved_gaps.len(), 1, "{case}");
        assert_eq!(
            r.status().unresolved_gaps[0].reason,
            GapReason::Recovery,
            "{case}"
        );
    }
}

// 대기와 복구 기한이 동시에 끝나면 다음 토큰 요청이나 연결을 시작하지 않음
#[tokio::test(start_paused = true)]
async fn recovery_stops_before_io_at_the_exact_deadline() {
    let deadline = Duration::from_millis(10);
    for cached in [true, false] {
        let connections = Arc::new(AtomicUsize::new(0));
        let issues = Arc::new(AtomicUsize::new(0));
        let source = Tokens {
            delay: Duration::ZERO,
            calls: issues.clone(),
        }
        .source();
        if cached {
            source.token().await.unwrap();
        }
        let mut r = WsRecovery::new(
            Factory {
                transports: VecDeque::new(),
                calls: connections.clone(),
            },
            source.clone(),
            SessionOptions::default(),
            RecoveryOptions {
                deadline,
                backoff: deadline,
                ..options()
            },
        )
        .unwrap();

        let started = Instant::now();
        {
            let recovering = r.recover();
            tokio::pin!(recovering);
            // 첫 폴링으로 재시도 대기 또는 토큰 발급 시작
            tokio::select! {
                biased;
                result = &mut recovering => panic!("기한 전에 복구 종료 {result:?}"),
                () = future::ready(()) => {},
            }
            if cached {
                // 재시도 때 토큰을 다시 요청하면 발급 횟수에 반영되도록 캐시 비우기
                source.clear().await.unwrap();
            } else {
                // 발급 완료 후 복구 작업은 기한에 처음 다시 폴링
                source.token().await.unwrap();
            }
            time::advance(deadline - started.elapsed()).await;
            assert!(matches!(recovering.await, Err(ClientError::Transport)));
        }
        // 호출 취소 뒤에도 실행 중일 수 있는 발급 작업까지 대기
        source.clear().await.unwrap();
        assert_eq!(issues.load(Ordering::SeqCst), 1, "캐시 사용 {cached}");
        assert_eq!(connections.load(Ordering::SeqCst), usize::from(cached));
        assert!(!r.status().connected);
    }
}

// 복구나 종료를 취소하면 연결을 재사용할 수 없는 상태로 전환
#[tokio::test(start_paused = true)]
async fn canceled_recover_and_shutdown_are_fail_closed() {
    let first = delayed(vec![(Duration::from_secs(1), ack("LOGIN"))]);
    let dropped = first.dropped.clone();
    let second = mock(vec![ack("LOGIN")]);
    let mut r = recovery(vec![first, second]);
    assert!(
        time::timeout(Duration::from_millis(5), r.recover())
            .await
            .is_err()
    );
    assert!(!r.status().connected);
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
    r.recover().await.unwrap();
    assert_eq!(r.status().unresolved_gaps.len(), 1);
    assert!(
        time::timeout(Duration::from_millis(1), r.shutdown())
            .await
            .is_err()
    );
    assert!(r.status().shutdown);
    assert!(!r.status().connected);
    assert!(r.recover().await.is_err());
    assert!(r.subscribe(&reg("005930")).await.is_err());
    r.shutdown().await.unwrap();
}

// 미국 구독은 항목 형태를 섞지 않고 종목과 거래소를 한 객체로 묶어 제거
#[tokio::test]
async fn us_objects_remove_atomically_without_mixing_entry_shapes() {
    let first = mock(vec![ack("LOGIN"), ack("REG"), ack("REG"), ack("REMOVE")]);
    let second = mock(vec![ack("LOGIN"), ack("REG")]);
    let log = second.sent.clone();
    let mut r = recovery(vec![first, second]);
    r.recover().await.unwrap();
    let entry = SubscriptionEntry::us_market(
        RealtimeType::UsTradePrice,
        vec![
            UsInstrument::new("AAA", UsExchange::Nasdaq).unwrap(),
            UsInstrument::new("BBB", UsExchange::Nyse).unwrap(),
        ],
    )
    .unwrap();
    let req = RealtimeSubscription::new(
        SubscriptionAction::Register,
        "1",
        RefreshMode::KeepGroup,
        vec![entry],
    )
    .unwrap();
    r.subscribe(&req).await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    let remove = RealtimeSubscription::new(
        SubscriptionAction::Remove,
        "1",
        RefreshMode::KeepGroup,
        vec![
            SubscriptionEntry::us_market(
                RealtimeType::UsTradePrice,
                vec![UsInstrument::new("AAA", UsExchange::Nasdaq).unwrap()],
            )
            .unwrap(),
        ],
    )
    .unwrap();
    r.subscribe(&remove).await.unwrap();
    assert_eq!(r.status().confirmed_entries, 2);
    assert!(r.next_event().await.is_err());
    r.recover().await.unwrap();
    let log = log.lock().unwrap();
    let data = log[1]["data"].as_array().unwrap();
    assert_eq!(data.len(), 2);
    assert_eq!(data[0]["item"][0]["jmcode"], "BBB");
    assert_eq!(data[1]["item"], json!(["005930"]));
}

// 미등록 구독 제거 요청이나 구독 용량 초과는 입출력 전에 거부
// 연결 공백 기록이 한도에 도달하면 입출력 전에 복구 거부
#[tokio::test]
async fn unknown_removal_capacity_and_gap_audit_reject_before_io() {
    let first = mock(vec![ack("LOGIN"), ack("REG")]);
    let log = first.sent.clone();
    let mut r = recovery(vec![first]);
    r.recover().await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    assert!(
        r.subscribe(&subscription(
            SubscriptionAction::Remove,
            RefreshMode::KeepGroup,
            "1",
            "000660"
        ))
        .await
        .is_err()
    );
    assert!(
        r.subscribe(&subscription(
            SubscriptionAction::Remove,
            RefreshMode::ReplaceGroup,
            "1",
            "005930"
        ))
        .await
        .is_err()
    );
    assert!(r.status().connected);
    assert_eq!(log.lock().unwrap().len(), 2);
    let opts = RecoveryOptions {
        max_entries: 1,
        max_gap_markers: 1,
        ..options()
    };
    let first = mock(vec![ack("LOGIN"), ack("REG")]);
    let sent = first.sent.clone();
    let connections = Arc::new(AtomicUsize::new(0));
    let tokens = Arc::new(AtomicUsize::new(0));
    let mut r = WsRecovery::new(
        Factory {
            transports: vec![Ok(first)].into(),
            calls: connections.clone(),
        },
        Tokens {
            delay: Duration::ZERO,
            calls: tokens.clone(),
        }
        .source(),
        SessionOptions::default(),
        opts,
    )
    .unwrap();
    r.recover().await.unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    assert!(matches!(
        r.subscribe(&reg("000660")).await,
        Err(ClientError::InvalidRequest(
            "subscription recovery capacity exceeded"
        ))
    ));
    assert_eq!(sent.lock().unwrap().len(), 2);
    assert!(r.status().connected);
    assert!(r.status().unresolved_gaps.is_empty());

    assert!(matches!(r.next_event().await, Err(ClientError::Transport)));
    assert!(matches!(
        r.recover().await,
        Err(ClientError::Protocol("WebSocket gap audit full"))
    ));
    assert_eq!(r.status().unresolved_gaps.len(), 1);
    assert_eq!(sent.lock().unwrap().len(), 2);
    assert_eq!(tokens.load(Ordering::SeqCst), 1);
    assert_eq!(connections.load(Ordering::SeqCst), 1);
}

// 그룹이 다른 확인 응답으로는 구성을 확정하거나 재등록하지 않음
#[tokio::test]
async fn wrong_group_ack_cannot_promote_or_replay_configuration() {
    for during_replay in [false, true] {
        let wrong = json!({"trnm":"REG","return_code":0,"grp_no":"999"});
        let first = mock(vec![
            ack("LOGIN"),
            if during_replay {
                ack("REG")
            } else {
                wrong.clone()
            },
        ]);
        let second = mock(vec![ack("LOGIN"), wrong]);
        let mut r = recovery(vec![first, second]);
        r.recover().await.unwrap();
        if during_replay {
            r.subscribe(&reg("005930")).await.unwrap();
            assert!(r.next_event().await.is_err(), "재등록 {during_replay}");
            assert!(r.recover().await.is_err(), "재등록 {during_replay}");
            assert_recovery_gaps(&r.status().unresolved_gaps, 1, "그룹 번호 불일치");
        } else {
            assert!(
                r.subscribe(&reg("005930")).await.is_err(),
                "재등록 {during_replay}"
            );
            assert_eq!(r.status().confirmed_groups, 0, "재등록 {during_replay}");
            assert_eq!(r.status().unresolved_gaps.len(), 1);
            assert_eq!(
                r.status().unresolved_gaps[0].reason,
                GapReason::SubscriptionUncertain
            );
        }
        assert!(!r.status().connected, "재등록 {during_replay}");
        assert_eq!(
            r.status().confirmed_generation,
            None,
            "재등록 {during_replay}"
        );
    }
}

// 세션 시간이 초과되면 새 연결에서 다시 로그인
// 연결 공백은 매번 기록
#[tokio::test(start_paused = true)]
async fn session_timeout_retries_new_factory_with_fresh_login_and_records_each_gap() {
    let first = delayed(vec![(Duration::from_secs(1), ack("LOGIN"))]);
    let dropped = first.dropped.clone();
    let second = mock(vec![ack("LOGIN")]);
    let log = second.sent.clone();
    let mut r = recovery(vec![first, second]);
    r.recover().await.unwrap();
    assert_eq!(dropped.load(Ordering::SeqCst), 1);
    assert_eq!(log.lock().unwrap().len(), 1);
    assert_eq!(log.lock().unwrap()[0]["trnm"], "LOGIN");
    assert_eq!(r.status().unresolved_gaps.len(), 1);
    assert_eq!(r.status().unresolved_gaps[0].generation, 1);
}

// 연결 생성과 재시도 대기에도 절대 마감 시간 적용
#[tokio::test(start_paused = true)]
async fn factory_and_backoff_are_inside_absolute_deadline() {
    struct SlowFactory(Duration, Option<Mock>);

    #[async_trait]
    impl WsTransportFactory for SlowFactory {
        type Transport = Mock;

        async fn connect(&mut self) -> Result<Mock, ClientError> {
            time::sleep(self.0).await;
            Ok(self.1.take().unwrap())
        }
    }

    let opts = RecoveryOptions {
        deadline: Duration::from_millis(10),
        ..options()
    };
    for delay in [opts.deadline, Duration::from_secs(1)] {
        let socket = mock(vec![ack("LOGIN")]);
        let sent = socket.sent.clone();
        let source = Tokens {
            delay: Duration::ZERO,
            calls: Arc::default(),
        }
        .source();
        source.token().await.unwrap();
        let mut r = WsRecovery::new(
            SlowFactory(delay, Some(socket)),
            source,
            SessionOptions::default(),
            opts.clone(),
        )
        .unwrap();
        let started = Instant::now();
        assert!(matches!(r.recover().await, Err(ClientError::Transport)));
        assert_eq!(started.elapsed(), opts.deadline);
        assert!(sent.lock().unwrap().is_empty(), "기한 이후 LOGIN 전송");
        assert!(!r.status().connected);
    }
    let calls = Arc::new(AtomicUsize::new(0));
    let opts = RecoveryOptions {
        deadline: Duration::from_millis(10),
        backoff: Duration::from_secs(1),
        ..options()
    };
    let mut r = WsRecovery::new(
        Factory {
            transports: VecDeque::new(),
            calls: calls.clone(),
        },
        Tokens {
            delay: Duration::ZERO,
            calls: Arc::default(),
        }
        .source(),
        SessionOptions::default(),
        opts,
    )
    .unwrap();
    assert!(
        time::timeout(Duration::from_millis(100), r.recover())
            .await
            .unwrap()
            .is_err()
    );
    assert_eq!(calls.load(Ordering::SeqCst), 1);
    assert_eq!(r.status().unresolved_gaps.len(), 2);
}

fn domestic_condition(seq: &str) -> Ka10173Request {
    serde_json::from_value(json!({"trnm":"CNSRREQ","seq":seq,"search_type":"1","stex_tp":"K"}))
        .unwrap()
}

fn us_condition(seq: &str) -> Usa20290Request {
    serde_json::from_value(json!({"trnm":"GCNSRREQ","seq":seq,"search_type":"1"})).unwrap()
}

fn domestic_clear(seq: &str) -> Ka10174Request {
    serde_json::from_value(json!({"trnm":"CNSRCLR","seq":seq})).unwrap()
}

fn us_clear(seq: &str) -> Usa20291Request {
    serde_json::from_value(json!({"trnm":"GCNSRCLR","seq":seq})).unwrap()
}

fn condition_ack(service: &str, seq: &str) -> Value {
    json!({"trnm":service,"return_code":0,"return_msg":"synthetic","seq":seq,"data":[]})
}

// 복구 후 조건검색 요청이 한도를 넘으면 이전 공백과 초기 결과, 대기 이벤트 유지
#[tokio::test(start_paused = true)]
async fn oversized_condition_change_preserves_recovered_session_and_snapshots() {
    let us = us_condition("1");
    let event = json!({"trnm":"REAL","data":[]});
    let first = mock(vec![ack("LOGIN"), ack("GCNSRREQ")]);
    let fresh = mock(vec![ack("LOGIN"), event.clone(), ack("GCNSRREQ")]);
    let sent = fresh.sent.clone();
    let mut r = recovery_with_limits(
        vec![first, fresh],
        options(),
        SessionOptions {
            max_frame_bytes: serde_json::to_vec(&us).unwrap().len(),
            ..Default::default()
        },
    );
    r.recover().await.unwrap();
    r.subscribe_us_condition(&us).await.unwrap();
    assert!(r.next_event().await.is_err());
    r.recover().await.unwrap();
    let before = r.status();

    assert!(matches!(
        r.subscribe_domestic_condition(&domestic_condition("2"))
            .await,
        Err(ClientError::InvalidRequest("WebSocket frame too large"))
    ));
    let after = r.status();
    assert!(after.connected);
    assert_eq!(after.confirmed_generation, before.confirmed_generation);
    assert_eq!(after.confirmed_conditions, 1);
    assert_eq!(after.unresolved_gaps, before.unresolved_gaps);
    assert_eq!(r.condition_replay_snapshots()[0].raw, ack("GCNSRREQ"));
    assert_eq!(sent.lock().unwrap().len(), 2);
    assert_eq!(r.pop_pending(), Some(event));
}

// 국내·미국 연속 조건검색은 새 스냅샷으로 재등록
// 키가 정확히 일치하는 조건만 해제
#[tokio::test]
async fn continuous_domestic_and_us_conditions_replay_fresh_snapshots_and_clear_exact_keys() {
    let first = mock(vec![
        ack("LOGIN"),
        condition_ack("CNSRREQ", "1"),
        condition_ack("GCNSRREQ", "1"),
    ]);
    let second = mock(vec![
        ack("LOGIN"),
        json!({"trnm":"REAL","fresh":true}),
        json!({"trnm":"CNSRREQ","return_code":0,"seq":"1","data":[{"jmcode":"synthetic-domestic"}],"future":"raw-preserved"}),
        json!({"trnm":"GCNSRREQ","return_code":0,"seq":"1","data":[{"jmcode":"synthetic-us","stexTp":"ND"}]}),
        condition_ack("CNSRCLR", "1"),
        condition_ack("GCNSRCLR", "1"),
    ]);
    let log = second.sent.clone();
    let third = mock(vec![ack("LOGIN")]);
    let third_log = third.sent.clone();
    let mut r = recovery(vec![first, second, third]);
    r.recover().await.unwrap();
    r.subscribe_domestic_condition(&domestic_condition("1"))
        .await
        .unwrap();
    r.subscribe_us_condition(&us_condition("1")).await.unwrap();
    assert_eq!(r.status().confirmed_conditions, 2);
    assert!(r.next_event().await.is_err());
    r.recover().await.unwrap();
    assert_eq!(r.condition_replay_snapshots().len(), 2);
    assert_eq!(r.condition_replay_snapshots()[0].generation, 2);
    assert_eq!(r.condition_replay_snapshots()[0].api_id, "ka10173");
    assert_eq!(
        r.condition_replay_snapshots()[0].raw["future"],
        "raw-preserved"
    );
    assert_eq!(r.condition_replay_snapshots()[1].api_id, "usa20290");
    assert_eq!(r.pop_pending().unwrap()["fresh"], true);
    {
        let log = log.lock().unwrap();
        assert_eq!(log.len(), 3);
        assert_eq!(log[1]["search_type"], "1");
        assert_eq!(log[2]["search_type"], "1");
    }
    r.clear_domestic_condition(&domestic_clear("1"))
        .await
        .unwrap();
    assert_eq!(r.status().confirmed_conditions, 1);
    r.clear_us_condition(&us_clear("1")).await.unwrap();
    assert_eq!(r.status().confirmed_conditions, 0);
    assert!(r.next_event().await.is_err());
    r.recover().await.unwrap();
    assert_eq!(third_log.lock().unwrap().len(), 1);
    assert!(r.condition_replay_snapshots().is_empty());
    assert!(!r.status().history_verified_complete);
    assert_eq!(r.status().unresolved_gaps.len(), 2);
}

// 조건 확인 응답에 결과 코드가 없거나 해제 요청을 취소하면 마지막 확정 상태 유지
#[tokio::test(start_paused = true)]
async fn missing_condition_ack_and_canceled_clear_keep_last_confirmed_state() {
    let first = delayed(vec![
        (Duration::ZERO, ack("LOGIN")),
        (Duration::ZERO, condition_ack("CNSRREQ", "1")),
        (Duration::from_secs(1), condition_ack("CNSRCLR", "1")),
    ]);
    let second = mock(vec![
        ack("LOGIN"),
        condition_ack("CNSRREQ", "1"),
        json!({"trnm":"GCNSRREQ","seq":"2"}),
    ]);
    let third = mock(vec![ack("LOGIN"), condition_ack("CNSRREQ", "1")]);
    let log = third.sent.clone();
    let mut r = recovery(vec![first, second, third]);
    r.recover().await.unwrap();
    r.subscribe_domestic_condition(&domestic_condition("1"))
        .await
        .unwrap();
    assert!(
        time::timeout(
            Duration::from_millis(5),
            r.clear_domestic_condition(&domestic_clear("1"))
        )
        .await
        .is_err()
    );
    assert_eq!(r.status().confirmed_conditions, 1);
    assert!(!r.status().connected);
    r.recover().await.unwrap();
    assert!(r.subscribe_us_condition(&us_condition("2")).await.is_err());
    assert_eq!(r.status().confirmed_conditions, 1);
    r.recover().await.unwrap();
    assert_eq!(log.lock().unwrap().len(), 2);
    assert_eq!(log.lock().unwrap()[1]["seq"], "1");
    assert_eq!(r.status().unresolved_gaps.len(), 2);
}

// 조건 재등록이 거부되거나 순번이 다르면 복구를 확정하지 않음
// 부분 스냅샷도 공개하지 않음
#[tokio::test]
async fn condition_replay_refusal_and_wrong_sequence_never_confirm_or_expose_partial_snapshots() {
    for reply in [
        json!({"trnm":"CNSRREQ","seq":"1","return_code":8}),
        json!({"trnm":"CNSRREQ","seq":"9","return_code":0}),
    ] {
        let first = mock(vec![ack("LOGIN"), condition_ack("CNSRREQ", "1")]);
        let second = mock(vec![ack("LOGIN"), reply.clone()]);
        // 다른 순번의 응답을 보류하면 다음 프레임을 읽기 전에 수신 한도에 도달
        let mut r = recovery_with_limits(
            vec![first, second],
            options(),
            SessionOptions {
                max_interleaved_frames: 1,
                ..Default::default()
            },
        );
        r.recover().await.unwrap();
        r.subscribe_domestic_condition(&domestic_condition("1"))
            .await
            .unwrap();
        assert!(r.next_event().await.is_err(), "{reply}");
        let result = r.recover().await;
        if reply["seq"] == "9" {
            assert!(
                matches!(
                    result,
                    Err(ClientError::Protocol(
                        "WebSocket response frame limit reached"
                    ))
                ),
                "{reply}"
            );
        } else {
            assert!(
                matches!(
                    result,
                    Err(ClientError::Api {
                        return_code: 8,
                        detail_code: None
                    })
                ),
                "{reply}"
            );
        }
        assert!(!r.status().connected, "{reply}");
        assert_eq!(r.status().confirmed_generation, None, "{reply}");
        assert!(r.condition_replay_snapshots().is_empty(), "{reply}");
        assert_eq!(r.status().confirmed_conditions, 1, "{reply}");
    }
}

// 모드 오류·기존 조건의 거래소 변경·미등록 조건 해제 거부
// 미국 조건 추가를 취소한 뒤 국내 조건을 K로 재등록
#[tokio::test(start_paused = true)]
async fn canceled_add_and_invalid_changes_preserve_confirmed_conditions() {
    let first = delayed(vec![
        (Duration::ZERO, ack("LOGIN")),
        (Duration::ZERO, condition_ack("CNSRREQ", "1")),
        (Duration::from_secs(1), condition_ack("GCNSRREQ", "1")),
    ]);
    let log = first.sent.clone();
    let fresh = mock(vec![ack("LOGIN"), condition_ack("CNSRREQ", "1")]);
    let replay = fresh.sent.clone();
    let mut r = recovery(vec![first, fresh]);
    r.recover().await.unwrap();
    r.subscribe_domestic_condition(&domestic_condition("1"))
        .await
        .unwrap();
    let mut changed = domestic_condition("1");
    changed.stex_tp = "A".into();
    assert!(r.subscribe_domestic_condition(&changed).await.is_err());
    let mut invalid = us_condition("1");
    invalid.search_type = "0".into();
    assert!(r.subscribe_us_condition(&invalid).await.is_err());
    assert!(r.clear_us_condition(&us_clear("1")).await.is_err());
    assert_eq!(log.lock().unwrap().len(), 2);
    assert!(r.status().connected);
    assert!(
        time::timeout(
            Duration::from_millis(5),
            r.subscribe_us_condition(&us_condition("1"))
        )
        .await
        .is_err()
    );
    assert_eq!(r.status().confirmed_conditions, 1);
    assert!(!r.status().connected);

    r.recover().await.unwrap();
    let sent = replay.lock().unwrap();
    assert_eq!(sent.len(), 2);
    assert_eq!(
        sent[1],
        json!({"trnm":"CNSRREQ","seq":"1","search_type":"1","stex_tp":"K"})
    );
}

// WebSocket 팩토리 생성 시 유효한 한도는 허용하고 크기나 기한이 0이면 거부
#[test]
fn websocket_factory_rejects_zero_frame_size_or_timeout() {
    use kiwoom_client::{rest::Environment, ws::WebSocketFactory};
    assert!(
        WebSocketFactory::with_explicit_network_opt_in(
            Environment::Sandbox,
            1024,
            Duration::from_secs(1)
        )
        .is_ok()
    );
    assert!(
        WebSocketFactory::with_explicit_network_opt_in(
            Environment::Production,
            0,
            Duration::from_secs(1)
        )
        .is_err()
    );
    assert!(
        WebSocketFactory::with_explicit_network_opt_in(
            Environment::Production,
            1024,
            Duration::ZERO
        )
        .is_err()
    );
}

// 복구 시 그룹·시장 정렬 순서도 확인하기 위해 처음에는 역순으로 등록
fn multi_configuration_initial_frames() -> Vec<Value> {
    vec![
        ack("LOGIN"),
        json!({"trnm":"REG","return_code":0,"grp_no":"2"}),
        json!({"trnm":"REG","return_code":0,"grp_no":"1"}),
        condition_ack("GCNSRREQ", "1"),
        condition_ack("CNSRREQ", "1"),
    ]
}

fn multi_configuration_replay_frames() -> Vec<Value> {
    vec![
        ack("LOGIN"),
        json!({"trnm":"REG","return_code":0,"grp_no":"1"}),
        json!({"trnm":"REG","return_code":0,"grp_no":"2"}),
        json!({"trnm":"CNSRREQ","return_code":0,"seq":"1","data":[],"attempt":"fresh-domestic"}),
        json!({"trnm":"GCNSRREQ","return_code":0,"seq":"1","data":[],"attempt":"fresh-us"}),
    ]
}

async fn confirm_multi_configuration(r: &mut WsRecovery<Factory>) {
    r.recover().await.unwrap();
    r.subscribe(&subscription(
        SubscriptionAction::Register,
        RefreshMode::KeepGroup,
        "2",
        "000660",
    ))
    .await
    .unwrap();
    r.subscribe(&reg("005930")).await.unwrap();
    r.subscribe_us_condition(&us_condition("1")).await.unwrap();
    r.subscribe_domestic_condition(&domestic_condition("1"))
        .await
        .unwrap();
    assert_eq!(r.status().confirmed_generation, Some(1));
}

fn expected_multi_replay() -> Vec<Value> {
    vec![
        json!({"trnm":"LOGIN","token":"synthetic-token"}),
        serde_json::to_value(subscription(
            SubscriptionAction::Register,
            RefreshMode::ReplaceGroup,
            "1",
            "005930",
        ))
        .unwrap(),
        serde_json::to_value(subscription(
            SubscriptionAction::Register,
            RefreshMode::ReplaceGroup,
            "2",
            "000660",
        ))
        .unwrap(),
        serde_json::to_value(domestic_condition("1")).unwrap(),
        serde_json::to_value(us_condition("1")).unwrap(),
    ]
}

fn assert_multi_configuration_unpublished(r: &WsRecovery<Factory>, case: &str) {
    let status = r.status();
    assert!(!status.connected, "{case}");
    assert_eq!(status.confirmed_generation, None, "{case}");
    assert_eq!(status.confirmed_groups, 2, "{case}");
    assert_eq!(status.confirmed_entries, 2, "{case}");
    assert_eq!(status.confirmed_conditions, 2, "{case}");
    assert!(!status.history_verified_complete, "{case}");
    assert!(r.condition_replay_snapshots().is_empty(), "{case}");
}

fn assert_recovery_gaps(gaps: &[RecoveryGap], attempts: usize, case: &str) {
    assert_eq!(gaps.len(), attempts + 1, "{case}");
    assert_eq!(gaps[0].generation, 1, "{case}");
    assert_eq!(gaps[0].reason, GapReason::ReceiveUncertain, "{case}");
    for (index, gap) in gaps[1..].iter().enumerate() {
        assert_eq!(gap.generation, index as u64 + 2, "{case}");
        assert_eq!(gap.reason, GapReason::Recovery, "{case}");
    }
}

fn assert_fresh_multi_snapshots(r: &WsRecovery<Factory>, generation: u64, case: &str) {
    assert!(r.status().connected, "{case}");
    assert_eq!(r.status().confirmed_generation, Some(generation), "{case}");
    let snapshots = r.condition_replay_snapshots();
    assert_eq!(snapshots.len(), 2, "{case}");
    assert_eq!(snapshots[0].generation, generation, "{case}");
    assert_eq!(snapshots[0].api_id, "ka10173", "{case}");
    assert_eq!(snapshots[0].raw["attempt"], "fresh-domestic", "{case}");
    assert_eq!(snapshots[1].generation, generation, "{case}");
    assert_eq!(snapshots[1].api_id, "usa20290", "{case}");
    assert_eq!(snapshots[1].raw["attempt"], "fresh-us", "{case}");
}

// 첫 그룹 ACK 뒤에 다음 그룹이 거부되거나 그룹 번호가 달라도 모든 확정 설정 유지
// 전송 오류로 재시도 횟수를 소진한 경우에도 같은 설정 유지
#[tokio::test]
async fn later_group_failure_discards_successful_subset_and_requires_fresh_full_replay() {
    for (reply, attempts) in [
        (Some(json!({"trnm":"REG","return_code":7})), 1),
        (
            Some(json!({"trnm":"REG","return_code":0,"grp_no":"999"})),
            1,
        ),
        (None, 2),
    ] {
        let case = format!("{reply:?}");
        let first = mock(multi_configuration_initial_frames());
        let initial_log = first.sent.clone();
        let initial_drop = first.dropped.clone();
        let mut transports = vec![first];
        let mut partial_logs = Vec::new();
        let mut partial_drops = Vec::new();
        for _ in 0..attempts {
            let mut frames = multi_configuration_replay_frames()[..2].to_vec();
            if let Some(reply) = &reply {
                frames.push(reply.clone());
            }
            let failed = mock(frames);
            partial_logs.push(failed.sent.clone());
            partial_drops.push(failed.dropped.clone());
            transports.push(failed);
        }
        let fresh = mock(multi_configuration_replay_frames());
        let fresh_log = fresh.sent.clone();
        transports.push(fresh);
        let mut r = recovery(transports);
        confirm_multi_configuration(&mut r).await;
        assert_eq!(initial_log.lock().unwrap().len(), 5, "{case}");
        assert!(r.next_event().await.is_err(), "{case}");
        assert_eq!(initial_drop.load(Ordering::SeqCst), 1, "{case}");
        let Err(error) = r.recover().await else {
            panic!("복구 성공 {case}")
        };
        match &reply {
            Some(value) if value["return_code"] == 7 => {
                assert!(
                    matches!(
                        error,
                        ClientError::Api {
                            return_code: 7,
                            detail_code: None
                        }
                    ),
                    "{case}"
                );
            },
            Some(_) => assert!(matches!(error, ClientError::Protocol(_)), "{case}"),
            None => assert!(matches!(error, ClientError::Transport), "{case}"),
        }
        assert_multi_configuration_unpublished(&r, &case);
        assert!(r.pop_pending().is_none(), "{case}");
        assert!(fresh_log.lock().unwrap().is_empty(), "{case}");
        for (log, dropped) in partial_logs.iter().zip(&partial_drops) {
            // 두 번째 REG 전송으로 첫 번째 REG의 ACK 검증 완료 확인
            assert_eq!(*log.lock().unwrap(), expected_multi_replay()[..3], "{case}");
            assert_eq!(dropped.load(Ordering::SeqCst), 1, "{case}");
        }
        let gaps = r.status().unresolved_gaps;
        assert_recovery_gaps(&gaps, attempts, &case);
        r.recover().await.unwrap();
        assert_eq!(
            *fresh_log.lock().unwrap(),
            expected_multi_replay(),
            "{case}"
        );
        assert_fresh_multi_snapshots(&r, attempts as u64 + 2, &case);
        assert_eq!(r.status().unresolved_gaps, gaps, "{case}");
        r.recover().await.unwrap();
        assert_eq!(fresh_log.lock().unwrap().len(), 5, "{case}");
    }
}

// 두 그룹과 첫 조건 스냅샷 복구에 성공해도 다음 조건이 실패하면 이벤트·스냅샷을 공개하지 않음
#[tokio::test]
async fn later_condition_failure_discards_earlier_snapshot_and_preserves_confirmed_configuration() {
    for reply in [
        json!({"trnm":"GCNSRREQ","seq":"1","return_code":8}),
        json!({"trnm":"GCNSRREQ","seq":"1"}),
    ] {
        let case = format!("{reply}");
        let first = mock(multi_configuration_initial_frames());
        let mut frames = multi_configuration_replay_frames()[..3].to_vec();
        frames.push(json!({"trnm":"REAL","attempt":"partial-event"}));
        frames.push(json!({"trnm":"CNSRREQ","return_code":0,"seq":"1","data":[],"attempt":"partial-domestic"}));
        frames.push(reply.clone());
        let failed = mock(frames);
        let failed_log = failed.sent.clone();
        let failed_drop = failed.dropped.clone();
        let fresh = mock(multi_configuration_replay_frames());
        let fresh_log = fresh.sent.clone();
        let mut r = recovery(vec![first, failed, fresh]);
        confirm_multi_configuration(&mut r).await;
        assert!(r.next_event().await.is_err(), "{case}");
        let Err(error) = r.recover().await else {
            panic!("복구 성공 {case}")
        };
        if reply.get("return_code").is_some() {
            assert!(
                matches!(
                    error,
                    ClientError::Api {
                        return_code: 8,
                        detail_code: None
                    }
                ),
                "{case}"
            );
        } else {
            assert!(matches!(error, ClientError::Protocol(_)), "{case}");
        }
        assert_eq!(
            *failed_log.lock().unwrap(),
            expected_multi_replay(),
            "{case}"
        );
        assert_eq!(failed_drop.load(Ordering::SeqCst), 1, "{case}");
        assert_multi_configuration_unpublished(&r, &case);
        assert!(r.pop_pending().is_none(), "{case}");
        assert!(fresh_log.lock().unwrap().is_empty(), "{case}");
        let gaps = r.status().unresolved_gaps;
        assert_recovery_gaps(&gaps, 1, &case);
        r.recover().await.unwrap();
        assert_eq!(
            *fresh_log.lock().unwrap(),
            expected_multi_replay(),
            "{case}"
        );
        assert_fresh_multi_snapshots(&r, 3, &case);
        assert!(r.pop_pending().is_none(), "{case}");
        assert_eq!(r.status().unresolved_gaps, gaps, "{case}");
    }
}

// 첫 그룹 ACK 또는 첫 조건 스냅샷 처리 뒤 지정한 수신 차례에 알림을 받아 복구 취소
#[tokio::test]
async fn canceled_recovery_after_ack_or_snapshot_keeps_pending_gap_and_requires_fresh_connection() {
    for receive_at in [3, 5] {
        let case = format!("수신 {receive_at}");
        let first = mock(multi_configuration_initial_frames());
        let entered = Arc::new(Notify::new());
        let mut partial = mock(multi_configuration_replay_frames());
        partial.receive_gate = Some((receive_at, entered.clone()));
        let partial_log = partial.sent.clone();
        let partial_drop = partial.dropped.clone();
        let fresh = mock(multi_configuration_replay_frames());
        let fresh_log = fresh.sent.clone();
        let mut r = recovery(vec![first, partial, fresh]);
        confirm_multi_configuration(&mut r).await;
        assert!(r.next_event().await.is_err(), "{case}");
        {
            let recovering = r.recover();
            tokio::pin!(recovering);
            tokio::select! {
                result = &mut recovering => panic!("{receive_at}번째 수신 전에 복구가 끝남 {result:?}"),
                result = time::timeout(Duration::from_secs(1), entered.notified()) => {
                    assert!(result.is_ok(), "{receive_at}번째 수신 대기 초과");
                }
            }
        }
        // 다음 요청 전송으로 앞선 ACK 또는 조건 결과의 처리 완료 확인
        assert_eq!(
            *partial_log.lock().unwrap(),
            expected_multi_replay()[..receive_at],
            "{case}"
        );
        assert_eq!(partial_drop.load(Ordering::SeqCst), 1, "{case}");
        assert_multi_configuration_unpublished(&r, &case);
        assert!(r.pop_pending().is_none(), "{case}");
        assert!(fresh_log.lock().unwrap().is_empty(), "{case}");
        let gaps = r.status().unresolved_gaps;
        assert_recovery_gaps(&gaps, 1, &case);
        assert!(
            matches!(r.next_event().await, Err(ClientError::Protocol(_))),
            "{case}"
        );
        assert_eq!(r.status().unresolved_gaps, gaps, "{case}");
        r.recover().await.unwrap();
        assert_eq!(
            *fresh_log.lock().unwrap(),
            expected_multi_replay(),
            "{case}"
        );
        assert_fresh_multi_snapshots(&r, 3, &case);
        assert_eq!(r.status().unresolved_gaps, gaps, "{case}");
    }
}

// seq가 없는 ACK는 단일 소유 세션에서 서비스 일치 여부만 확인
// 응답 원문과 별도로 같은 시장의 각 요청 순번 보존
#[tokio::test]
async fn omitted_condition_sequence_ack_is_accepted_with_only_service_correlation() {
    let domestic = json!({"trnm":"CNSRREQ","return_code":0,"data":[],"future":"without-seq"});
    let us = json!({"trnm":"GCNSRREQ","return_code":0,"data":[]});
    let frames = vec![ack("LOGIN"), domestic.clone(), domestic.clone(), us.clone()];
    let first = mock(frames.clone());
    let fresh = mock(frames);
    let log = fresh.sent.clone();
    let mut r = recovery(vec![first, fresh]);
    r.recover().await.unwrap();
    let reply = r
        .subscribe_domestic_condition(&domestic_condition("1"))
        .await
        .unwrap();
    assert!(reply.acknowledged);
    assert_eq!(reply.raw, domestic);
    assert!(reply.raw.get("seq").is_none());
    r.subscribe_domestic_condition(&domestic_condition("3"))
        .await
        .unwrap();
    let reply = r.subscribe_us_condition(&us_condition("2")).await.unwrap();
    assert!(reply.acknowledged);
    assert_eq!(reply.raw, us);
    assert!(reply.raw.get("seq").is_none());
    assert_eq!(r.status().confirmed_conditions, 3);
    assert!(r.next_event().await.is_err());
    r.recover().await.unwrap();
    assert_eq!(
        *log.lock().unwrap(),
        vec![
            json!({"trnm":"LOGIN","token":"synthetic-token"}),
            serde_json::to_value(domestic_condition("1")).unwrap(),
            serde_json::to_value(domestic_condition("3")).unwrap(),
            serde_json::to_value(us_condition("2")).unwrap(),
        ]
    );
    let snapshots = r.condition_replay_snapshots();
    assert_eq!(snapshots.len(), 3);
    assert_eq!(snapshots[0].requested_seq, "1");
    assert_eq!(snapshots[0].raw, domestic);
    assert_eq!(snapshots[1].requested_seq, "3");
    assert_eq!(snapshots[1].raw, domestic);
    assert_eq!(snapshots[2].requested_seq, "2");
    assert_eq!(snapshots[2].raw, us);
    assert!(
        snapshots
            .iter()
            .all(|snapshot| snapshot.generation == 2 && snapshot.raw.get("seq").is_none())
    );
    assert_eq!(r.status().confirmed_generation, Some(2));
    assert!(!r.status().history_verified_complete);
}

// 실시간 구독과 조건을 추가하는 두 경로 모두 전송·상태 변경 전에 합산 한도 검증
// 새 그룹을 추가할 때는 그룹 수 한도도 검증
#[tokio::test]
async fn group_and_combined_feed_condition_capacity_reject_before_io() {
    for (max_groups, max_entries) in [(1, 4), (2, 2)] {
        let case = format!("그룹 {max_groups}, 항목 {max_entries}");
        let first = mock(vec![
            ack("LOGIN"),
            ack("REG"),
            condition_ack("CNSRREQ", "1"),
            condition_ack("CNSRREQ", "1"),
        ]);
        let log = first.sent.clone();
        let mut r = recovery_with_options(
            vec![first],
            RecoveryOptions {
                max_groups,
                max_entries,
                ..options()
            },
        );
        r.recover().await.unwrap();
        r.subscribe(&reg("005930")).await.unwrap();
        r.subscribe_domestic_condition(&domestic_condition("1"))
            .await
            .unwrap();
        assert!(
            matches!(
                r.subscribe(&subscription(
                    SubscriptionAction::Register,
                    RefreshMode::KeepGroup,
                    "2",
                    "000660"
                ))
                .await,
                Err(ClientError::InvalidRequest(_))
            ),
            "{case}"
        );
        assert_eq!(log.lock().unwrap().len(), 3, "{case}");
        if max_entries == 2 {
            // 같은 그룹에 추가해도 조건 한 항목을 포함하면 합산 한도 초과
            assert!(
                matches!(
                    r.subscribe(&reg("000660")).await,
                    Err(ClientError::InvalidRequest(_))
                ),
                "{case}"
            );
            assert!(
                matches!(
                    r.subscribe_us_condition(&us_condition("2")).await,
                    Err(ClientError::InvalidRequest(_))
                ),
                "{case}"
            );
            assert_eq!(log.lock().unwrap().len(), 3, "{case}");
        }
        let status = r.status();
        assert!(status.connected, "{case}");
        assert_eq!(status.confirmed_generation, Some(1), "{case}");
        assert_eq!(status.confirmed_groups, 1, "{case}");
        assert_eq!(status.confirmed_entries, 1, "{case}");
        assert_eq!(status.confirmed_conditions, 1, "{case}");
        assert!(status.unresolved_gaps.is_empty(), "{case}");
        // 기존 조건 교체는 용량을 더 쓰지 않으므로 한도에 도달해도 허용
        r.subscribe_domestic_condition(&domestic_condition("1"))
            .await
            .unwrap();
        assert_eq!(log.lock().unwrap().len(), 4, "{case}");
        assert_eq!(r.status().confirmed_conditions, 1, "{case}");
    }
}

// 단조 시계로 표현할 수 없는 복구 기한·재시도 대기 시간·세션 제한 시간은 생성 시 입출력 없이 거부
#[test]
fn duration_max_recovery_limits_are_rejected_without_factory_or_token_io() {
    for overflow in ["복구 기한", "재시도 대기", "세션 기한"] {
        let mut opts = options();
        let mut session_options = SessionOptions::default();
        match overflow {
            "복구 기한" => opts.deadline = Duration::MAX,
            "재시도 대기" => opts.backoff = Duration::MAX,
            _ => session_options.timeout = Duration::MAX,
        }
        let calls = Arc::new(AtomicUsize::new(0));
        let token_calls = Arc::new(AtomicUsize::new(0));
        let result = WsRecovery::new(
            Factory {
                transports: VecDeque::new(),
                calls: calls.clone(),
            },
            Tokens {
                delay: Duration::ZERO,
                calls: token_calls.clone(),
            }
            .source(),
            session_options,
            opts,
        );
        assert!(
            matches!(result, Err(ClientError::InvalidRequest(_))),
            "{overflow}"
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0, "{overflow}");
        assert_eq!(token_calls.load(Ordering::SeqCst), 0, "{overflow}");
    }
}

// LOGIN 중 거절 응답을 받으면 즉시 중단
// 결과 코드나 상세 코드가 8005이면 다음 복구에서만 해당 토큰 교체
// 8031이면 기존 토큰 재사용
#[tokio::test]
async fn login_rejects_only_the_token_used_for_that_attempt() {
    for (service, code, message, detail, expected) in [
        ("LOGIN", 8005, "private", None, 2),
        ("REG", 8005, "private", None, 2),
        ("LOGIN", -1, "[8005:private]", Some(8005), 2),
        ("LOGIN", 1, "private CODE=8005", Some(8005), 2),
        ("LOGIN", 8031, "private", None, 1),
    ] {
        let calls = Arc::new(AtomicUsize::new(0));
        let source = Tokens {
            delay: Duration::ZERO,
            calls: calls.clone(),
        }
        .source();
        let old = source.token().await.unwrap();
        let refused = mock(vec![
            json!({"trnm":service,"return_code":code,"return_msg":message}),
        ]);
        let first = refused.sent.clone();
        let second = mock(vec![ack("LOGIN")]);
        let connections = Arc::new(AtomicUsize::new(0));
        let factory = Factory {
            transports: VecDeque::from([Ok(refused), Ok(second)]),
            calls: connections.clone(),
        };
        let mut recovery = WsRecovery::new(
            factory,
            source.clone(),
            SessionOptions::default(),
            options(),
        )
        .unwrap();
        let error = recovery.recover().await.unwrap_err();
        assert!(
            matches!(error,ClientError::Api{return_code,detail_code} if return_code==code && detail_code==detail)
        );
        assert!(!format!("{error} {error:?} {recovery:?}").contains("private"));
        assert_eq!(first.lock().unwrap().len(), 1);
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(connections.load(Ordering::SeqCst), 1);
        recovery.recover().await.unwrap();
        assert_eq!(calls.load(Ordering::SeqCst), expected);
        if expected == 2 {
            // 문자열이 같은 새 토큰도 이전 시도의 늦은 거절로부터 보호
            old.reject();
            source.token().await.unwrap();
            assert_eq!(calls.load(Ordering::SeqCst), 2);
        }
    }
}

#[tokio::test]
async fn issuance_failure_is_redacted_before_opening_a_socket() {
    let calls = Arc::new(AtomicUsize::new(0));
    let factory = Factory {
        transports: VecDeque::new(),
        calls: calls.clone(),
    };
    let source = TokenSource::builder(|_| async { Err("private-credentials".into()) }).build();
    let mut recovery =
        WsRecovery::new(factory, source, SessionOptions::default(), options()).unwrap();
    let error = recovery.recover().await.unwrap_err();
    assert!(matches!(
        error,
        ClientError::Protocol("token acquisition failed")
    ));
    assert!(!format!("{error} {error:?} {recovery:?}").contains("private"));
    assert_eq!(calls.load(Ordering::SeqCst), 0);
}
