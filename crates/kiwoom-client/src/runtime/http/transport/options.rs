//! 인증 방식과 실제 HTTP 전송에만 적용하는 정책

use std::{fmt, sync::Arc, time::Duration};

use kelson_http_client::TokenSource;
use kiwoom_core::Secret;
use kiwoom_domain::auth::TokenRequest;

use crate::runtime::auth::ExpiryInterpreter;

/// 조회와 금융 변경에 사용할 인증 방식
#[non_exhaustive]
pub enum HttpAuth {
    /// 자동 갱신하지 않는 Bearer 토큰
    Fixed(Secret),
    /// 첫 요청부터 필요할 때마다 발급할 자격 증명과 만료 시각 해석 정책
    Credentials {
        /// 발급과 갱신 때마다 사용할 앱 키와 시크릿을 담은 토큰 요청
        request: TokenRequest,
        /// 발급 응답의 `expires_dt`를 UTC 만료 시각으로 바꾸는 정책
        expiry: Arc<dyn ExpiryInterpreter>,
    },
    /// 호출자가 발급과 만료 검증을 맡는 공유 공급원
    Source(TokenSource),
}

impl fmt::Debug for HttpAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HttpAuth([REDACTED])")
    }
}

/// 한 전송기 안에서 공유하는 HTTP 정책
///
/// 자격 증명으로 자동 발급할 때 남은 수명이 1초 이하인 토큰은 거부
/// 요청 간격 대기가 30초를 넘으면 WebSocket 복구나 `token_source().token()`에서
/// 시작한 발급도 30초 기한을 넘겨 실패할 수 있음
#[derive(Clone, Debug)]
pub struct HttpOptions {
    /// 조회 재시도 횟수, 기본 2, 최대 5, 갱신 가능한 인증의 401 재전송 1회는 별도
    pub max_read_retries: usize,
    /// 발급을 포함한 요청 시작 간격, 기본 200 ms, 최대 60초, 0이면 간격 없음
    pub min_request_interval: Duration,
    /// 전체 간격에 더해 공개된 TR별 호출 한도 적용, 기본 활성화
    pub published_rate_limits: bool,
}

impl Default for HttpOptions {
    fn default() -> Self {
        Self {
            max_read_retries: 2,
            min_request_interval: Duration::from_millis(200),
            published_rate_limits: true,
        }
    }
}
