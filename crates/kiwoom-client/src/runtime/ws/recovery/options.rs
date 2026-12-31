//! 복구 시도와 보관 상태의 한도

use std::time::Duration;

/// 시도·전체 기한·확인된 구독·공백 기록의 복구 한도
#[derive(Debug, Clone)]
pub struct RecoveryOptions {
    /// 복구 시도의 최대 횟수
    pub max_attempts: usize,

    /// 토큰 획득·팩토리 연결·LOGIN·구독 재등록·재시도 대기까지 포함하는 전체 기한
    pub deadline: Duration,

    /// 두 번째 시도부터 적용하며 전체 기한에 포함되는 대기 시간
    pub backoff: Duration,

    /// 확인된 실시간 그룹의 최대 개수
    pub max_groups: usize,

    /// 실시간 원자 항목과 연속 조건검색을 합친 최대 개수
    pub max_entries: usize,

    /// 감사 기록이 한도에 도달하면 새 공백 기록이 필요한 작업을 차단
    ///
    /// 미해결 공백은 삭제하지 않음
    pub max_gap_markers: usize,
}

impl Default for RecoveryOptions {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            deadline: Duration::from_secs(60),
            backoff: Duration::from_secs(1),
            max_groups: 100,
            max_entries: 1000,
            max_gap_markers: 1000,
        }
    }
}
