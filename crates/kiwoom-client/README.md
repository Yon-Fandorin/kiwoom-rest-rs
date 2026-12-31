# kiwoom-client

키움증권 REST·WebSocket API의 비공식 Rust 클라이언트입니다. 국내·미국주식 조회, 실시간 구독과 조건검색을 지원합니다. 주문·환전처럼 계좌를 바꾸는 요청(금융 변경)은 기본적으로 차단합니다.

## 시작하기

Rust 1.101 이상에서 `Cargo.toml`에 의존성을 추가합니다.

```toml
[dependencies]
kiwoom-client = "0.1"
```

[설치와 첫 조회](https://github.com/Yon-Fandorin/kiwoom-rest-rs#설치)에서 예제에 필요한 `tokio` 설정을 확인할 수 있습니다. 시간대는 `kiwoom_client::chrono::FixedOffset`으로 지정합니다. 저장소에서 예제를 실행할 때는 모의투자용 키를 `KIWOOM_APP_KEY`와 `KIWOOM_SECRET_KEY`에 설정합니다. 환경 변수는 예제에서만 읽습니다.

- [stock_info.rs](https://github.com/Yon-Fandorin/kiwoom-rest-rs/blob/main/crates/kiwoom-client/examples/stock_info.rs)는 삼성전자 종목 정보(`ka10001`)를 조회합니다.
- [realtime_trades.rs](https://github.com/Yon-Fandorin/kiwoom-rest-rs/blob/main/crates/kiwoom-client/examples/realtime_trades.rs)는 주식체결(`0B`)을 최대 3건 출력합니다. 전체 대기 시간은 60초로 제한합니다.

```sh
cargo run -p kiwoom-client --example stock_info
cargo run -p kiwoom-client --example realtime_trades
```

`rest::Client::new(transport, options)`에 `rest::Transport` 구현과 `rest::ClientOptions`를 전달합니다. 생성 시에는 연결을 열지 않습니다. 요청·응답은 `domain::market`, `domain::accounts` 등에서 가져옵니다. 증권사에 연결하지 않는 [모의 호출 테스트](https://github.com/Yon-Fandorin/kiwoom-rest-rs/blob/main/crates/kiwoom-client/tests/layered_calls.rs)도 있습니다.

## 인증

`rest::HttpTransport::with_explicit_network_opt_in`에 서버 환경, 인증 방식, `rest::HttpOptions`를 전달합니다. 인증 방식은 세 가지입니다.

- `HttpAuth::Fixed(token)`은 호출자가 제공한 토큰을 갱신 없이 사용합니다. 제어 문자가 없는 ASCII 문자열이어야 하며 빈 값이나 공백뿐인 값은 `InvalidRequest`로 거부합니다.
- `HttpAuth::Credentials { request, expiry }`는 `TokenRequest`와 만료 시각 해석 규칙으로 토큰을 자동 발급합니다. 만료 시각을 해석할 수 없거나 남은 수명이 1초 이하면 거부합니다.
- `HttpAuth::Source(source)`는 호출자가 제공한 `TokenSource`에 발급과 만료 검사를 맡깁니다.

`http.token_source()`는 고정 토큰이면 `None`, 그 외에는 WebSocket과 공유할 수 있는 공급원을 반환합니다. 예제의 `CompactExpiryWithOffset`은 `expires_dt`를 한국 표준시로 해석합니다. [공개 가이드](https://openapi.kiwoom.com/guide/apiGuideContents/a1/au10001)의 예시에는 14자리 문자열만 있으므로 사용할 시간대는 직접 확인해야 합니다.

자동 발급은 첫 요청 때 시작합니다. 동시 요청은 발급 결과를 공유하며 토큰은 메모리에만 보관합니다. 만료 30초 전부터, 수명이 짧으면 절반이 지난 뒤부터 요청이 있을 때 갱신합니다. 조기 갱신에 실패해도 기존 토큰이 만료되거나 거절되지 않았다면 계속 쓸 수 있습니다.

갱신 기한 30초에는 호출 한도 대기도 포함합니다. WebSocket 복구나 `token_source().token()`에서 시작한 발급도 대기 중에 기한을 넘길 수 있습니다. 발급 실패 후에는 1초와 발급 서버의 `Retry-After` 중 더 긴 시간 동안 추가 발급을 보류합니다. 시계가 표현할 수 없는 지연은 1초로 처리합니다. 발급에 실패하고 쓸 수 있는 토큰도 없으면 `HttpTransport`는 `ClientError::Protocol("token acquisition failed")`를 반환합니다.

직접 호출하는 `token`과 `revoke`는 공급원 상태를 바꾸지 않습니다. 직접 발급과 자동 발급 모두 `token_type`이 `Bearer`인지, `token`이 비었거나 공백뿐인지 확인합니다. 발급 중 호출을 취소하면 발급은 끝날 수 있지만 대기하던 요청은 보내지 않습니다.

## 연속 조회

`kt00015_page`와 `ust21100_page`의 첫 요청에는 `None`을 전달합니다. 다음 페이지 커서는 제어 문자가 없는 ASCII 1~50바이트여야 하며 공백만으로는 쓸 수 없습니다. 잘못된 커서는 토큰 발급과 전송 전에 `ClientError::InvalidRequest("invalid continuation cursor")`로 거부합니다. 단일 페이지는 `cont-yn=Y`인데 `next-key`가 빠진 경우에도 받은 헤더 값을 보존합니다.

전체 페이지를 수집하는 메서드는 `cont-yn=Y`일 때 `next-key`가 없거나 공백뿐이거나 50바이트를 넘거나 반복되면 중단합니다. `ClientOptions.max_pages`(기본 100)에 도달해도 다음 페이지가 남으면 `ClientError::PageLimit`을 반환합니다.

## HTTP 호출 한도

`HttpOptions.min_request_interval`은 기본 200ms, 최대 60초입니다. 0으로 설정하면 전체 간격을 없앱니다. `published_rate_limits`는 기본적으로 켜져 있으며 `false`로 설정하면 TR별 한도만 해제합니다.

| 대상 | TR별 한도 |
| --- | --- |
| [공지 68번](https://openapi.kiwoom.com/board/Board0101View?seqid=68)의 국내 계좌 TR, [국내 예약·소수점 조회](https://openapi.kiwoom.com/board/Board0101View?seqid=69), 뉴스 조회, `ka00190`·`ka00196`·`ka04196` | 초당 1회 |
| [공지 73번](https://openapi.kiwoom.com/board/Board0101View?seqid=73)의 국내 시세·차트 51개 TR | 한시적으로 초당 3회 |
| 미국주식 `usa10099` | 초당 3회와 60초당 5회를 함께 적용 |
| 환전 조회 [`ust31300`](https://openapi.kiwoom.com/m/guide/apiguide/41/ust31300)·[`ust31301`](https://openapi.kiwoom.com/m/guide/apiguide/41/ust31301) | 각각 초당 5회 |
| 환전 신청 `ust31302` | 초당 1회 |
| ID가 `us`로 시작하는 나머지 HTTP TR | 초당 3회 |
| 그 밖의 국내 TR(`kt00010`·`kt00011`·`kt00012`, 예약·소수점 주문 포함)과 OAuth | 초당 5회 |

표는 SDK가 기본으로 적용하는 한도입니다. [키움 REST API 소개](https://openapi.kiwoom.com/intro)는 미국주식 피크타임을 한국 시간 오전 9~10시로 안내하지만 SDK는 해당 한도를 종일 적용합니다. 모의투자의 계좌별 TR당 초당 1회 제한은 별도로 적용하지 않습니다. TR별 값은 [`domain::registry::published_limits`](https://github.com/Yon-Fandorin/kiwoom-rest-rs/blob/main/crates/kiwoom-domain/src/registry/limits.rs)에서 확인할 수 있습니다.

`HttpTransport` 하나에서 OAuth와 조회·금융 변경이 전체 간격을 공유합니다. 후속 페이지와 인증 갱신 뒤 재전송도 각각 한 번씩 셉니다. 다른 전송기나 프로세스, 외부 공급원이 자체적으로 보내는 발급 요청은 집계에 들어가지 않습니다. 한 TR이 기다리는 동안 다른 TR은 전체 간격과 자체 한도가 허용하면 시작할 수 있습니다. 대기 중에 취소하면 호출 횟수를 차감하지 않습니다.

## 전송과 인증 정책

기본 전송 규격은 HTTP/1.1입니다. 고정된 증권사 주소로만 보내며 자동 리다이렉트를 따르지 않습니다. 전송 시도당 기한은 30초, 응답 본문 한도는 8 MiB입니다. 호출 전체에 기한이 필요하면 호출자가 따로 설정합니다. HTTP 전송은 `HTTPS_PROXY` 등 프록시 환경 변수를 따릅니다.

조회는 연결·응답 전 실패나 HTTP 429·502~504에서 `HttpOptions.max_read_retries`(기본 2회, 최대 5회) 안에서 재시도합니다. `Retry-After`가 잘못됐거나 누적 재시도 대기가 30초를 넘으면 중단합니다. 토큰과 호출 한도 대기는 별도입니다. 갱신 가능한 조회는 이 횟수와 별개로 첫 401에서 한 번만 갱신해 다시 보냅니다. 두 번째 401에서는 새 토큰을 유지합니다.

### 오류 판정과 재전송 중단

2xx 본문의 `return_code`가 0이 아닌 정수이면 결과 코드와 `return_msg`의 첫 네 자리 상세 코드를 확인합니다. 8005는 401로, 1700~1702는 429로 처리합니다. 잘린 `[8005:`도 인식합니다. `CODE=8005` 앞뒤에 문자·숫자·밑줄·마침표가 붙으면 인식하지 않습니다. 8010·8031·8103만으로는 갱신하지 않습니다.

`api-id`, `cont-yn`, `next-key`, `retry-after`는 없어도 됩니다. 중복이나 비ASCII 문자·제어 문자가 있거나 응답 ID가 다르면 재전송 없이 `Protocol`로 끝납니다. 첫 401에서 갱신 가능한 토큰은 이 검사 전에 이미 거절된 상태입니다.

4xx·5xx 본문은 최대 5초 기다립니다. 본문에서 판정한 거절까지 포함해 오류 응답은 64 KiB 이하의 완전한 JSON만 사용합니다. 나머지 오류 본문과 3xx는 `Null`로 처리하며 다시 읽지 않습니다. 2xx·3xx의 최초 본문 판정에는 전송 기한을 적용합니다.

- HTTP 오류에 `Retry-After`가 있거나 0이 아닌 정수 코드가 없으면 `ClientError::Http`에 상태와 대기 시간을 담습니다. `Retry-After`의 초 단위 숫자와 HTTP 날짜를 모두 해석하며 남은 시간은 초 단위로 올림합니다. 해석할 수 없으면 대기 시간은 `None`입니다. 본문이 멈추거나 끊겨도 유지합니다.
- `ClientError::Api`에는 `return_code`와 `detail_code`만 남습니다. 2xx에서 이벤트 스트림, 잘못된 JSON이나 정수 코드 누락은 `Protocol`, 본문 수신 실패는 `Transport`입니다. 타입별 메서드는 실패하거나 해석하지 못한 본문을 반환하지 않습니다.

### 금융 변경과 취소

OAuth 발급·폐기와 금융 변경은 자동 재전송하지 않습니다. 금융 변경은 기본적으로 차단합니다. 요청 검증과 토큰 발급 전에 `ClientOptions.writes`가 `WritePolicy::ExplicitOptIn`인지 확인합니다. 금융 변경에는 연속 조회가 없습니다. `HttpTransport`는 금융 변경 요청의 복제본을 `ClientError::WritesDisabled`로 거부하므로 직접 구현한 `Transport`에서는 `HttpRequest` 원본을 그대로 넘겨야 합니다. 호출을 중간에 취소해도 서버가 이미 받은 요청을 되돌릴 수 없습니다. 전송 뒤 처리 여부가 불확실하면 다시 제출하기 전에 주문·체결 내역 등을 확인해야 합니다.

## WebSocket 세션

`ws::WsSession`은 로그인과 구독, 조건검색을 처리합니다. `ws::WsRecovery`는 호출자가 `recover()`를 실행할 때 연결과 로그인을 진행하고, 확인 응답을 받은 구독을 다시 등록합니다.

구독 요청 타입은 `ws::subscription`에서, 피드 종류는 `ws::realtime::RealtimeType`에서 가져옵니다. 미국 종목을 구독할 때는 `UsInstrument::new`에 종목 코드와 `domain::common::UsExchange`를 전달합니다.

다음은 [체결 예제](https://github.com/Yon-Fandorin/kiwoom-rest-rs/blob/main/crates/kiwoom-client/examples/realtime_trades.rs)에서 HTTP 토큰 공급원을 공유하고 삼성전자를 등록하는 부분입니다.

```rust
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
```

`ws.next_event()`로 받은 실시간 메시지는 `ws::realtime::decode_realtime`으로 해석합니다. [키움 REST API 소개](https://openapi.kiwoom.com/intro)에 따르면 세션당 실시간 시세는 국내·미국 합계 200종목, 실시간 조건검색은 국내·미국 각각 10건이며 결과는 최대 100종목입니다. SDK는 이 한도를 강제하지 않습니다.

세션은 한 번에 요청 하나만 처리합니다. 조건검색 목록·검색 응답에서는 `return_code`가 선택 필드이므로 생략하면 `acknowledged=false`입니다. `REG`·`REMOVE`·조건검색 해제 응답에서는 필수 필드이므로 생략하면 응답 해석에 실패합니다.

요청과 응답 양쪽에 있는 `seq`와 `grp_no`만 대조합니다. 순번이 다른 응답은 대기열에 보관하고 일치하는 응답을 계속 기다립니다. 기다리는 동안 기한이나 프레임·대기열 한도를 넘으면 오류를 반환합니다. 그룹 번호가 다르면 세션을 무효화하고 오류를 반환합니다. 응답에 그룹 번호나 순번이 빠지면 해당 서비스의 응답만 확인할 수 있습니다. 서버가 모든 구독을 반영했는지는 알 수 없습니다. 전송·프로토콜 실패, 시간 초과나 진행 중인 요청 취소 후에는 새 연결과 세션이 필요합니다.

## 구독 복구

`WsRecovery`는 응답 타입이 맞고 `return_code`가 정수 0일 때만 변경을 확정합니다. 응답에 `grp_no`나 `seq`가 있으면 요청과 대조합니다. 확인하지 못한 변경은 자동으로 다시 보내지 않습니다.

- `REG`의 `refresh=0`은 그룹을 교체하고 `1`은 항목을 추가합니다. 같은 항목을 여러 번 등록해도 요청은 매번 그대로 전송합니다. 복구 목록에서만 미국 종목 객체를 종목별로 나누고 직렬화 결과가 같은 항목을 하나로 합칩니다. `item` 생략과 `[""]`는 구분합니다. `REMOVE`는 `refresh=1`로 확정된 항목을 정확히 지정해야 합니다. 그룹 교체와 와일드카드 해제의 의미는 확인되지 않았습니다.
- 실시간 구독·조건검색 변경 요청이나 변경 후 그룹 전체를 재등록할 `REG`가 `SessionOptions.max_frame_bytes`를 초과하면 전송 전에 거부합니다. 한도와 같으면 허용합니다. 크기 초과로 거부해도 기존 연결과 구독, 대기 이벤트를 유지하고 공백을 기록하지 않습니다. `WebSocketFactory`의 `max_frame_bytes`도 세션 한도 이상으로 설정합니다.
- 연속 조건검색은 시장과 순번으로 구분합니다. 국내 거래소를 바꾸려면 먼저 같은 순번의 해제를 확인해야 합니다. 국내는 `ka10173`과 `ka10174`, 미국은 `usa20290`과 `usa20291`로 등록·해제합니다.

연결이 끊기면 호출자가 `recover()`를 실행합니다. 시도마다 연결 전에 토큰을 확인하고, 연결 중 만료에 대비해 LOGIN 직전에 다시 확인합니다. 로그인 후 확정된 그룹마다 `REG`를 한 번씩 보내고 연속 조건검색을 다시 등록합니다. 목록과 단건 검색은 제외합니다. 전송 실패만 재시도하며 토큰 획득부터 재시도 대기까지 전체 기한과 시도 횟수를 적용합니다. 대기가 기한과 동시에 끝나도 다음 작업을 시작하지 않습니다.

모든 응답을 확인한 뒤에만 새 세션과 조건검색 초기 결과를 공개합니다. `condition_replay_snapshots()`는 현재 연결 세대의 API ID, 요청한 조건 순번(`requested_seq`)과 원본 JSON을 제공합니다. 응답에 `seq`가 없어도 요청 순번은 남습니다. 조건검색 변경을 시작하면 기존 결과를 지웁니다. 대기 중 수신한 `REAL`은 세션 버퍼 한도 안에서 순서대로 보관합니다.

구독 변경·수신·복구 도중 실패하거나 취소하면 해당 연결과 버퍼를 버리고 `status().unresolved_gaps`에 공백을 남깁니다. 재연결로 놓친 이벤트를 복원할 수 없습니다. 별도 이력과 대조해야 하며 `history_verified_complete`는 항상 `false`입니다. 공백 기록이 가득 차면 구독 변경·수신·복구를 중단합니다. `shutdown()`은 기존 공백만 유지하고 종료가 실패하거나 취소돼도 재연결을 막습니다. 구독 설정과 초기 결과, 공백은 프로세스를 다시 시작하면 사라집니다.

## WebSocket 전송

HTTP와 WebSocket은 같은 rustls 설정으로 내장 webpki-roots와 서버 이름을 검증합니다. 호출자가 기본 provider를 설치하지 않았으면 전역 설치 없이 ring을 사용합니다.

`WebSocketFactory`를 만들 때는 한도만 검사하며 연결을 열지 않습니다. `ws::WebSocketTransport`는 `kelson-websocket`으로 고정된 증권사 주소에 `wss`로 연결합니다. 인증서 오류처럼 다시 시도해도 해결되지 않는 연결 오류는 `ClientError::Protocol`로 복구를 중단합니다.

`ws::WsSession`은 JSON `PING`을 제외한 모든 서비스 메시지에서 `return_code`가 있으면 검사합니다. 0이 아닌 정수이면 `return_msg`에서 상세 코드를 찾아 API 오류를 반환합니다.

`ws::WsRecovery`가 LOGIN 응답을 기다리는 중에 결과 코드나 상세 코드가 8005인 API 오류를 받으면 해당 시도에 쓴 토큰만 무효로 표시합니다. 다른 서비스에서 온 오류도 마찬가지입니다. 다음 요청이나 복구 때는 공급원에서 토큰을 다시 받습니다. 로그인 후에는 구독 재등록이나 이벤트 수신 중에 같은 오류가 발생해도 토큰을 무효로 표시하지 않습니다. 직접 로그인하는 `ws::WsSession::login(&Secret)`은 토큰 수명을 관리하지 않습니다.

연결 기한은 DNS 조회, TCP 연결, TLS 협상과 업그레이드 전체에 적용합니다. 이 기한 안에서 DNS가 반환한 주소마다 TCP 연결을 최대 5초씩 차례로 시도합니다. `TCP_NODELAY` 설정에 실패해도 연결을 유지합니다.

`max_frame_bytes`는 보내고 받는 메시지의 크기 한도입니다. 수신 중 프로토콜 Ping을 읽으면 자동으로 Pong을 보냅니다. 미처 보내지 못한 Pong은 다음 송수신이나 연결 종료 때 이어서 보냅니다. Ping·Pong만 이어져도 세션·복구 기한은 연장되지 않습니다. `tungstenite` 로그 대상의 `DEBUG`·`TRACE`에는 종료 사유, 업그레이드 헤더와 LOGIN 토큰을 포함한 메시지 원문이 남을 수 있으므로 `INFO` 이상으로 설정하는 편이 안전합니다.

`ws::WsSession`의 작업에는 `SessionOptions.timeout`이 적용되지만 `ws::WsTransport::send`·`receive`·`close`에는 자체 기한이 없습니다. 직접 호출할 때는 기한을 따로 설정합니다. 송신 도중 기한으로 `send`를 취소한 연결은 다시 쓸 수 없습니다. `close`는 상대의 종료 프레임을 기다립니다. `ws::WsSession::close`와 `ws::WsRecovery::shutdown`은 상대가 응답하지 않으면 `SessionOptions.timeout`(기본 30초)까지 기다린 뒤 `ClientError::Transport`를 반환합니다.

## 원본 값과 지원 범위

페이지·WebSocket 응답의 원본 JSON과 문자열 형태의 금액·수량·FID를 보존합니다. 부호·패딩·빈 문자열을 경제적 값으로 정규화하지 않으며, 선택 컬렉션의 생략은 명시적인 빈 배열과 구분합니다. 응답 필드의 세금·결제 의미나 과거 환율 환산 값을 자동으로 추정하지 않습니다.

`Debug` 출력에 계좌번호와 거래 내역이 포함될 수 있으므로 로그에 남길 때 주의하세요.

선택 필드의 생략과 `null`이 모두 `None`으로 해석될 때는 원본 JSON으로 구분합니다. 원본 타입은 `kiwoom_client::serde_json::Value`로 사용할 수 있습니다.

## 라이선스

[MIT](LICENSE-MIT) 또는 [Apache-2.0](LICENSE-APACHE) 중 하나를 선택해 사용할 수 있습니다.
