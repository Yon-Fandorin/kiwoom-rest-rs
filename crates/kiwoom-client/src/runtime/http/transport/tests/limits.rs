use std::{
    pin::{Pin, pin},
    time::{Instant, SystemTime},
};

use tokio::sync::watch;

use super::*;

const DEADLINE: Duration = Duration::from_secs(5);

#[derive(Clone)]
struct ObservedClock {
    clock: FakeClock,
    waits: watch::Sender<Option<Instant>>,
}

impl Clock for ObservedClock {
    fn now(&self) -> Instant {
        self.clock.now()
    }

    fn wall_time(&self) -> SystemTime {
        self.clock.wall_time()
    }

    fn sleep_until(&self, deadline: Instant) -> Pin<Box<dyn Future<Output = ()> + Send + '_>> {
        Box::pin(async move {
            self.waits.send_replace(Some(deadline));
            self.clock.sleep_until(deadline).await;
        })
    }
}

impl ObservedClock {
    fn new() -> Self {
        Self {
            clock: FakeClock::new(),
            waits: watch::Sender::new(None),
        }
    }

    fn advance(&self, millis: u64) {
        self.clock.advance(Duration::from_millis(millis)).unwrap();
    }

    // 발급 기한과 구분해 요청이 한도 해제 시각까지 대기하는지 확인
    async fn waiting(&self, request: impl Future, millis: u64) {
        let expected = self.now() + Duration::from_millis(millis);
        self.waits.send_replace(None);
        let mut waits = self.waits.subscribe();
        tokio::select! {
            _ = request => panic!("{millis}ms 대기 전에 요청 종료"),
            result = time::timeout(DEADLINE, waits.wait_for(|at| *at == Some(expected))) => {
                result.expect("호출 한도 대기 없음").unwrap();
            }
        }
    }
}

#[tokio::test]
async fn tr_windows_survive_calls_without_blocking_other_ids() {
    for enabled in [true, false] {
        let clock = ObservedClock::new();
        let mut server = Server::start([]).await;
        let http = server.transport(
            fixed(),
            HttpOptions {
                published_rate_limits: enabled,
                ..fast()
            },
            clock.clone(),
        );
        let client = Client::new(http, ClientOptions::default()).unwrap();
        let account = Kt00018Request {
            qry_tp: "1".into(),
            dmst_stex_tp: "KRX".into(),
        };
        client.kt00018(&account).await.unwrap();
        assert!(server.next().await.contains("kt00018"));
        let mut second = pin!(client.kt00018(&account));
        if enabled {
            clock.advance(999);
            clock.waiting(&mut second, 1).await;
            time::timeout(DEADLINE, client.ka00001(&Ka00001Request {}))
                .await
                .unwrap()
                .unwrap();
            assert!(server.next().await.contains("ka00001"));
            clock.advance(1);
        }
        time::timeout(DEADLINE, second).await.unwrap().unwrap();
        assert!(server.next().await.contains("kt00018"));
        server.no_more();
    }
}

#[tokio::test]
async fn issuance_and_replay_share_spacing() {
    let clock = ObservedClock::new();
    let mut server = Server::start([issued("one"), reply(401, "", ""), issued("two"), ok()]).await;
    let http = server.transport(automatic(), HttpOptions::default(), clock.clone());
    let client = Client::new(http, ClientOptions::default()).unwrap();
    let mut query = pin!(client.ka00001(&Ka00001Request {}));
    for id in ["au10001", "ka00001", "au10001"] {
        clock.waiting(&mut query, 200).await;
        assert!(server.next().await.contains(id));
        server.no_more();
        clock.advance(200);
    }
    time::timeout(DEADLINE, query).await.unwrap().unwrap();
    assert!(server.next().await.contains("Bearer two"));
}

#[tokio::test]
async fn cancelling_a_paced_order_leaves_no_background_submission() {
    let mut server = Server::start([issued("first")]).await;
    let clock = ObservedClock::new();
    let http = server.transport(automatic(), HttpOptions::default(), clock.clone());
    let source = http.token_source().unwrap();
    let client = Client::new(
        http,
        ClientOptions {
            writes: WritePolicy::ExplicitOptIn,
            ..Default::default()
        },
    )
    .unwrap();
    source.token().await.unwrap();
    assert!(server.next().await.contains("au10001"));
    clock.waiting(client.kt10000(&order()), 200).await;
    clock.advance(200);
    time::timeout(DEADLINE, client.ka00001(&Ka00001Request {}))
        .await
        .unwrap()
        .unwrap();
    assert!(server.next().await.contains("ka00001"));
    server.no_more();
}

#[tokio::test]
async fn cancelling_a_wait_does_not_consume_the_next_tr_slot() {
    let clock = ObservedClock::new();
    let mut server = Server::start([]).await;
    let http = server.transport(fixed(), fast(), clock.clone());
    let query = |key: &str| {
        let mut request = HttpRequest::read_only("/api/dostk/acnt", "kt00018", json!({}));
        request.continuation = Some(key.to_owned());
        http.execute(request)
    };

    query("first").await.unwrap();
    assert!(server.next().await.contains("next-key: first"));
    clock.advance(500);
    clock.waiting(query("cancelled"), 500).await;
    clock.advance(499);
    let mut next = query("next");
    clock.waiting(&mut next, 1).await;
    server.no_more();
    clock.advance(1);
    time::timeout(DEADLINE, next).await.unwrap().unwrap();
    assert!(server.next().await.contains("next-key: next"));
    server.no_more();
}

// 공개 표에서 시간 구간이 두 개인 종목 목록과 하나인 차트에 각각 모든 한도 적용
#[tokio::test]
async fn all_published_windows_are_attached_to_the_registered_tr() {
    for (id, path, times) in [
        ("ka10081", "/api/dostk/chart", &[0, 0, 0, 1000][..]),
        (
            "usa10099",
            "/api/us/stkinfo",
            &[0, 0, 0, 1000, 1000, 60_000][..],
        ),
    ] {
        let clock = ObservedClock::new();
        let server = Server::start([]).await;
        let http = server.transport(fixed(), fast(), clock.clone());
        let mut previous = 0;
        for &at in times {
            let call = HttpRequest::read_only(path, id, json!({}));
            let mut sending = pin!(http.execute(call));
            if at > previous {
                clock.advance(at - previous - 1);
                clock.waiting(&mut sending, 1).await;
                clock.advance(1);
            }
            time::timeout(DEADLINE, sending).await.unwrap().unwrap();
            previous = at;
        }
    }
}

#[tokio::test]
async fn a_token_expiring_during_a_tr_wait_is_replaced_before_send() {
    let clock = ObservedClock::new();
    // 발급 시 남은 수명 1.001초
    clock.advance(999);
    let short = issued("short").replace("20990101000000", "19700101000002");
    let mut server = Server::start([short, ok(), issued("new"), ok()]).await;
    let client = Client::new(
        server.transport(automatic(), fast(), clock.clone()),
        ClientOptions::default(),
    )
    .unwrap();
    let request = Kt00018Request {
        qry_tp: "1".into(),
        dmst_stex_tp: "KRX".into(),
    };
    client.kt00018(&request).await.unwrap();
    assert!(server.next().await.contains("au10001"));
    assert!(server.next().await.contains("Bearer short"));
    let mut next = pin!(client.kt00018(&request));
    clock.waiting(&mut next, 1000).await;
    clock.advance(1001);
    time::timeout(DEADLINE, next).await.unwrap().unwrap();
    assert!(server.next().await.contains("au10001"));
    assert!(server.next().await.contains("Bearer new"));
    server.no_more();
}
