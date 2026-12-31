//! 페이지 상한과 금융 변경 정책

use super::super::WritePolicy;

/// 전송 방식과 무관한 호출 정책
#[derive(Debug, Clone)]
pub struct ClientOptions {
    /// 전체 조회의 페이지 상한, 기본 100, 허용 범위 1..=10000
    pub max_pages: usize,
    /// 금융 변경 정책, 기본값은 [`WritePolicy::Deny`]
    pub writes: WritePolicy,
}

impl Default for ClientOptions {
    fn default() -> Self {
        Self {
            max_pages: 100,
            writes: WritePolicy::Deny,
        }
    }
}
