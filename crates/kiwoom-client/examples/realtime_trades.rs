#![expect(clippy::print_stdout, reason = "예제에서 체결 시각과 현재가 출력")]

use std::{env, error::Error, sync::Arc, time::Duration};

use kiwoom_client::{
    auth::{CompactExpiryWithOffset, TokenRequest},
    chrono::FixedOffset,
    core::Secret,
    rest::{Environment, HttpAuth, HttpOptions, HttpTransport},
    ws::{
        RecoveryOptions, SessionOptions, WebSocketFactory, WsRecovery,
        realtime::{RealtimePayload, RealtimeType, decode_realtime},
        subscription::{RealtimeSubscription, RefreshMode, SubscriptionAction, SubscriptionEntry},
    },
};
use tokio::time::timeout;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    timeout(Duration::from_secs(60), watch_trades()).await?
}

async fn watch_trades() -> Result<(), Box<dyn Error>> {
    let app_key = Secret::new(env::var("KIWOOM_APP_KEY").map_err(|_| "KIWOOM_APP_KEY 설정 필요")?);
    let secret_key =
        Secret::new(env::var("KIWOOM_SECRET_KEY").map_err(|_| "KIWOOM_SECRET_KEY 설정 필요")?);
    // 가이드에 만료 시각의 시간대가 명시되지 않아 이 예제에서는 한국 표준시로 해석
    let kst = FixedOffset::east_opt(9 * 60 * 60).ok_or("잘못된 시간대 오프셋")?;
    let environment = Environment::Sandbox;
    let http = HttpTransport::with_explicit_network_opt_in(
        environment,
        HttpAuth::Credentials {
            request: TokenRequest::new(app_key, secret_key),
            expiry: Arc::new(CompactExpiryWithOffset::new(kst)),
        },
        HttpOptions::default(),
    )?;
    let tokens = http.token_source().ok_or("토큰 공급원 필요")?;
    let session = SessionOptions::default();
    let factory = WebSocketFactory::with_explicit_network_opt_in(
        environment,
        session.max_frame_bytes,
        Duration::from_secs(10),
    )?;
    let mut ws = WsRecovery::new(factory, tokens, session, RecoveryOptions::default())?;
    ws.recover().await?;

    let entry = SubscriptionEntry::domestic(RealtimeType::StockExecution, Some("005930"))?;
    let request = RealtimeSubscription::new(
        SubscriptionAction::Register,
        "1",
        RefreshMode::KeepGroup,
        vec![entry],
    )?;
    ws.subscribe(&request).await?;

    let mut remaining = 3;
    'events: loop {
        let event = ws.next_event().await?;
        if event["trnm"] != "REAL" {
            continue;
        }
        let frame = decode_realtime(&event.to_string())?;
        for item in frame.data.into_iter().flatten() {
            let Some(RealtimePayload::StockExecution(trade)) = item.values else {
                continue;
            };
            println!(
                "체결 시각 {:?}, 현재가 {:?}",
                trade.execution_time, trade.current_price
            );
            remaining -= 1;
            if remaining == 0 {
                break 'events;
            }
        }
    }
    ws.shutdown().await?;
    Ok(())
}
