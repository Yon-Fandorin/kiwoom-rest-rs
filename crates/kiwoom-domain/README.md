# kiwoom-domain

키움증권 REST·WebSocket API의 비공식 Rust SDK에서 요청·응답 타입과 검증 규칙을 제공합니다. API 호출에는 [kiwoom-client](https://github.com/Yon-Fandorin/kiwoom-rest-rs/tree/main/crates/kiwoom-client)를 사용합니다. 네트워크 연결 없이 계약만 사용하려면 이 크레이트를 직접 추가합니다.

```toml
[dependencies]
kiwoom-domain = "0.1"
```

`accounts`, `market`, `orders` 등에서 업무별 요청과 응답을 찾을 수 있습니다. 실시간 구독에는 `ws::subscription`, 메시지 해석에는 `ws::realtime`, 조건검색에는 `ws::conditions`를 사용합니다. 각 타입의 Rust 문서에서 API ID를 누르면 키움 가이드의 필드 표로 이동합니다.

주문 수량·가격·금액과 `ust31490.uv`에는 ASCII 숫자와 소수점만 쓸 수 있습니다. 부호·구분자·지수 표기는 거부하며 환전 금액에는 별도 규칙이 적용됩니다.

주문번호와 예약 주문번호는 앞자리 0을 보존합니다. 선택 항목인 `kt00008.strt_dcd_seq`, `ust21150.fr_ord_no`, `ust21205.fr_rsrv_ord_no`는 값이 없으면 빈 문자열을 보내지 말고 생략하세요.

`registry`는 HTTP API ID와 경로, 조회와 금융 변경(주문·환전 등)을 구분합니다. `registry::published_limits`는 TR별 호출 한도를 반환합니다. 요청 간격과 대기 시간은 클라이언트가 관리합니다.

## 라이선스

[MIT](LICENSE-MIT) 또는 [Apache-2.0](LICENSE-APACHE) 중 하나를 선택해 사용할 수 있습니다.
