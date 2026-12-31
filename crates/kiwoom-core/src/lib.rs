//! 키움증권 REST·WebSocket 클라이언트가 공유하는 값과 오류 타입
//!
//! 서버 선택에는 [`Environment`], 앱 키와 토큰 보관에는 [`Secret`] 사용
//!
//! HTTP 응답의 타입별 필드와 원본 JSON은 [`Page`], 요청 검증·전송·응답 오류는
//! [`ClientError`]에서 확인
//!
//! 네트워크 연결이나 토큰 발급은 `kiwoom-client`에서 담당

mod environment;
mod error;
mod page;
mod secret;

pub use environment::Environment;
pub use error::ClientError;
pub use page::Page;
pub use secret::Secret;
