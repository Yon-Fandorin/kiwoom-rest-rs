#![expect(clippy::print_stdout, reason = "예제에서 종목명과 현재가 출력")]

use std::{env, error::Error, sync::Arc};

use kiwoom_client::{
    auth::{CompactExpiryWithOffset, TokenRequest},
    chrono::FixedOffset,
    core::Secret,
    domain::market::Ka10001Request,
    rest::{Client, ClientOptions, Environment, HttpAuth, HttpOptions, HttpTransport},
};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn Error>> {
    let app_key = Secret::new(env::var("KIWOOM_APP_KEY").map_err(|_| "KIWOOM_APP_KEY 설정 필요")?);
    let secret_key =
        Secret::new(env::var("KIWOOM_SECRET_KEY").map_err(|_| "KIWOOM_SECRET_KEY 설정 필요")?);
    // 가이드에 만료 시각의 시간대가 명시되지 않아 이 예제에서는 한국 표준시로 해석
    let kst = FixedOffset::east_opt(9 * 60 * 60).ok_or("잘못된 시간대 오프셋")?;
    let http = HttpTransport::with_explicit_network_opt_in(
        Environment::Sandbox,
        HttpAuth::Credentials {
            request: TokenRequest::new(app_key, secret_key),
            expiry: Arc::new(CompactExpiryWithOffset::new(kst)),
        },
        HttpOptions::default(),
    )?;
    let client = Client::new(http, ClientOptions::default())?;
    let request = Ka10001Request {
        stk_cd: "005930".into(),
    };
    for page in client.ka10001(&request).await? {
        println!(
            "종목명 {:?}, 현재가 {:?}",
            page.typed.stk_nm, page.typed.cur_prc
        );
    }
    Ok(())
}
