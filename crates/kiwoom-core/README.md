# kiwoom-core

키움증권 REST·WebSocket API의 비공식 Rust SDK에서 공통으로 쓰는 `Secret`, `ClientError`, `Environment`, `Page<T>`를 제공합니다. API 호출과 인증에는 [kiwoom-client](https://github.com/Yon-Fandorin/kiwoom-rest-rs/tree/main/crates/kiwoom-client)를 사용합니다.

```toml
[dependencies]
kiwoom-core = "0.1"
```

`Page<T>`는 타입으로 해석한 응답과 원본 JSON, 연속 조회 헤더를 함께 보관합니다. `Secret`은 디버그 출력에서 값을 가리지만 직렬화하거나 `expose()`를 호출하면 원문을 반환합니다.

전송 실패는 `ClientError::Transport`, 응답 형식·연속 조회·세션 상태 오류는 `ClientError::Protocol`로 구분합니다. 주문·환전 요청을 보낸 뒤 이런 오류가 발생하면 서버의 처리 여부를 별도로 확인해야 합니다.

## 라이선스

[MIT](LICENSE-MIT) 또는 [Apache-2.0](LICENSE-APACHE) 중 하나를 선택해 사용할 수 있습니다.
