# kiwoom-rest-rs

[![crates.io](https://img.shields.io/crates/v/kiwoom-client.svg)](https://crates.io/crates/kiwoom-client)
[![docs.rs](https://img.shields.io/docsrs/kiwoom-client)](https://docs.rs/kiwoom-client)

키움증권 REST·WebSocket API를 Rust에서 호출하는 비공식 클라이언트입니다. 키움증권의 제휴나 보증 없이 독립적으로 개발했습니다.

Unofficial Rust client for the Kiwoom Securities REST and WebSocket APIs. Documentation is in Korean.

- 공개 API 377개의 요청·응답 또는 실시간 데이터 타입
- `HttpAuth::Credentials` 사용 시 접근 토큰 자동 발급·갱신
- REST 연속 조회, TR별 호출 한도 적용과 일시적 오류 시 조회 재시도
- WebSocket 실시간 구독·조건검색과 `recover()`로 재연결한 뒤 확정된 구독 재등록
- 주문·환전 기본 차단, 명시적으로 허용해도 자동 재시도 없음
- 응답의 원본 JSON과 금액·수량 문자열 보존

## 준비

[키움 REST API 이용안내](https://openapi.kiwoom.com/intro/serviceInfo)에 따라 사용을 신청하고 호출할 IP를 등록합니다. 실전투자와 모의투자의 키는 따로 발급합니다. 예제에서는 모의투자용 App Key와 App Secret을 각각 환경 변수 `KIWOOM_APP_KEY`와 `KIWOOM_SECRET_KEY`로 받습니다.

[공식 오류 코드표](https://openapi.kiwoom.com/errorcode/errorCodeView)에 따르면 `8030`은 앱 키의 실전·모의 구분이 접속한 서버와 다를 때, `8050`은 호출한 IP가 등록되지 않았을 때 발생합니다.

## 설치

`Cargo.toml`에 다음 의존성을 추가합니다.

```toml
[dependencies]
kiwoom-client = "0.1"
tokio = { version = "1", features = ["macros", "rt", "time"] }
```

## 첫 조회

[stock_info.rs](crates/kiwoom-client/examples/stock_info.rs)를 `src/main.rs`에 넣고 `cargo run`으로 실행하면 모의투자 서버에 삼성전자의 종목명과 현재가를 요청합니다.

```rust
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
```

저장소에서는 `cargo run -p kiwoom-client --example stock_info`로 실행합니다. [realtime_trades.rs](crates/kiwoom-client/examples/realtime_trades.rs)는 같은 키로 삼성전자 주식체결(`0B`)을 등록하고 최대 3건을 출력합니다. 연결부터 종료까지 전체 대기 시간은 최대 60초입니다.

## 주문 차단과 재시도

주문·환전처럼 계좌를 바꾸는 요청(금융 변경)은 기본적으로 `WritePolicy::Deny`로 차단합니다. `ClientOptions.writes`를 `WritePolicy::ExplicitOptIn`으로 설정해도 자동으로 다시 보내지 않습니다. 시간 초과 등으로 처리 여부가 불확실하면 다시 제출하기 전에 주문·체결 내역 등을 확인해야 합니다.

## 지원 범위

[공개 가이드](https://openapi.kiwoom.com/m/guide/apiguide?dummyVal=0)의 API 377개에 대해 타입을 정의하고 로컬 모의 테스트로 검사했습니다. REST는 `rest::Client`, WebSocket은 `ws::WsSession`으로 호출합니다. 요청·응답 타입은 `domain`에 있습니다. OCX 방식은 지원하지 않습니다.

| 분야 | API 수 | 모듈 |
| --- | ---: | --- |
| 국내·미국 종목 정보와 시세 | 97 | `domain::market` |
| 순위·수급·관심종목 | 74 | `domain::analytics` |
| 계좌·거래내역 | 61 | `domain::accounts` |
| 차트·업종 | 42 | `domain::charts` |
| 주문·예약 주문·소수점 거래·환전 | 42 (조회 12, 변경 30) | `domain::orders` |
| ELW·ETF·테마·환율 등 | 28 | `domain::products` |
| 토큰 발급·폐기 | 2 | `domain::auth` |
| 실시간 피드 | 23 | 구독은 `ws::subscription`, 메시지 해석은 `ws::realtime` |
| 조건검색 | 8 | `ws::conditions` |

## 키움 API 변경 따라가기

저장소에 포함된 [스킬](.agents/skills/kiwoom-api-maintainer/SKILL.md)은 공개 가이드의 API 목록과 계약 표를 [기준 지문](.agents/skills/kiwoom-api-maintainer/api-guide-baseline.json)과 비교합니다. 계약 수정까지 요청하면 상세 문서를 확인한 뒤 코드와 모의 테스트를 함께 갱신합니다.

- Codex에서 `$kiwoom-api-maintainer 공개 가이드 변경과 계약 영향을 확인해 줘`
- Claude Code에서 `/kiwoom-api-maintainer 공개 가이드 변경과 계약 영향을 확인해 줘`

에이전트 없이도 저장소 루트에서 Python 3으로 실행할 수 있습니다. 매번 새 경로를 지정하세요.

```sh
tool=.agents/skills/kiwoom-api-maintainer/scripts/track_public_guide.py
run=local/api-maintenance/$(date +%Y%m%d-%H%M%S)
python3 "$tool" capture --out "$run"
python3 "$tool" diff --after "$run/snapshot.json" --out "$run/diff.json"
cat "$run/diff.json"
```

비교 종료 코드는 차이가 없으면 `0`, 변경 후보가 있으면 `1`, 수집이 불완전하거나 비교할 수 없으면 `2`입니다. 표 밖의 설명·공지·예제와 실제 서버 동작은 확인하지 않습니다.

## 문서

- [클라이언트 사용법과 호출 한도](crates/kiwoom-client/README.md)
- [API 목록과 테스트 근거](crates/kiwoom-domain/api-inventory.json)
- [변경 이력](CHANGELOG.md)

## 빌드와 검사

`rust-toolchain.toml`에 고정한 Rust 1.101.0으로 빌드하고 서식 검사에는 nightly를 씁니다.

```sh
cargo build --workspace --locked
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo +nightly-2026-11-19 fmt --all --check
```

## 버전

Rust 1.101 이상이 필요합니다. `kiwoom-client`, `kiwoom-domain`, `kiwoom-core`는 같은 버전으로 배포합니다. 0.x에서는 부 버전이 오르면 호환성이 깨질 수 있습니다. 새 버전으로 옮기는 방법은 [CHANGELOG.md](CHANGELOG.md)에 안내합니다.

응답 타입에는 필드가 추가될 수 있습니다. 패턴으로 응답을 분해할 때는 `..`로 나머지 필드를 생략합니다.

## 기여와 문의

버그 신고와 기능 제안은 [GitHub 이슈](https://github.com/Yon-Fandorin/kiwoom-rest-rs/issues)에서 받습니다. API 문제를 제보할 때는 API ID와 `return_code`를 적고 앱 키, 토큰, 계좌번호는 지워야 합니다.

보안 문제는 [SECURITY.md](SECURITY.md)에 따라 비공개로 신고해 주세요.

별도로 명시하지 않는 한, 이 프로젝트에 제출한 기여물에도 추가 조건 없이 MIT와 Apache-2.0 두 라이선스를 적용합니다.

## 책임과 약관

이 프로젝트는 투자 조언을 제공하지 않습니다. 사용 결과와 투자 손실에 대한 책임은 사용자에게 있습니다. 키움증권의 이용약관과 호출 한도는 직접 확인해야 합니다.

## 라이선스

직접 작성한 코드와 문서는 [MIT](LICENSE-MIT) 또는 [Apache License 2.0](LICENSE-APACHE) 중 하나를 선택해 사용할 수 있습니다. 키움증권의 명칭과 상표는 각 권리자에게 귀속됩니다. 두 라이선스는 키움증권의 상표와 공식 문서·스키마에 적용되지 않습니다. 공식 자료를 재배포하려면 권한을 별도로 확인해야 합니다. 실행 파일을 배포할 때는 포함된 의존성의 라이선스 고지도 함께 제공합니다.
