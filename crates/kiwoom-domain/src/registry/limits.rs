//! 공개 가이드 기준 HTTP TR별 호출 한도 (2026-12-29 확인)
//!
//! 각 TR 상세 화면의 한도 적용
//! 공지로 낮아진 국내 시세·차트 초당 3회와 국내 계좌 초당 1회는 추후 변경 가능

use std::time::Duration;

/// 길이가 `window`인 임의의 구간에 적용할 요청 시작 횟수 한도
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub struct CallLimit {
    /// 해당 구간에 같은 TR의 요청을 시작할 수 있는 최대 횟수
    pub calls: usize,
    /// 요청 시작 횟수를 합산하는 이동 구간의 길이
    pub window: Duration,
}

const fn per_second(calls: usize) -> CallLimit {
    CallLimit {
        calls,
        window: Duration::from_secs(1),
    }
}

const ONE_PER_SECOND: &[&str] = &[
    "ka00190", "ka00196", "ka04196", "ka07020", "ka07021", "ka14640", "kt00001", "kt00002",
    "kt00003", "kt00004", "kt00005", "kt00007", "kt00008", "kt00009", "kt00013", "kt00015",
    "kt00016", "kt00017", "kt00018", "kt03317", "kt03318", "kt14404", "kt14405", "kt14406",
    "kt14407", "kt14430", "kt14641", "kt50020", "kt50021", "kt50030", "kt50031", "kt50032",
    "kt50075", "ust31302",
];

const THREE_PER_SECOND: &[&str] = &[
    "ka10004", "ka10005", "ka10006", "ka10007", "ka10011", "ka10044", "ka10045", "ka10046",
    "ka10047", "ka10060", "ka10063", "ka10064", "ka10066", "ka10078", "ka10079", "ka10080",
    "ka10081", "ka10082", "ka10083", "ka10086", "ka10094", "ka11079", "ka11080", "ka11081",
    "ka11082", "ka11083", "ka11094", "ka20004", "ka20005", "ka20006", "ka20007", "ka20008",
    "ka20019", "ka50010", "ka50012", "ka50079", "ka50080", "ka50081", "ka50082", "ka50083",
    "ka50087", "ka50091", "ka50092", "ka50100", "ka50101", "ka90005", "ka90006", "ka90007",
    "ka90008", "ka90010", "ka90013",
];

const ONCE: &[CallLimit] = &[per_second(1)];

const THREE_TIMES: &[CallLimit] = &[per_second(3)];

const FIVE_TIMES: &[CallLimit] = &[per_second(5)];

const US_STOCK_LIST: &[CallLimit] = &[
    per_second(3),
    CallLimit {
        calls: 5,
        window: Duration::from_secs(60),
    },
];

/// 등록된 HTTP TR에 동시에 적용되는 공개 호출 한도
///
/// 미국주식 TR에 명시된 피크타임 초당 3회 한도는 시간대와 관계없이 항상 적용
/// 등록 여부는 [`implemented_id`](super::implemented_id)로 별도 확인
/// 미등록 ID도 `us`로 시작하면 초당 3회, 그 밖에는 초당 5회 반환
pub fn published_limits(id: &str) -> &'static [CallLimit] {
    if ONE_PER_SECOND.contains(&id) {
        ONCE
    } else if id == "usa10099" {
        US_STOCK_LIST
    } else if matches!(id, "ust31300" | "ust31301") {
        FIVE_TIMES
    } else if THREE_PER_SECOND.contains(&id) || id.starts_with("us") {
        THREE_TIMES
    } else {
        FIVE_TIMES
    }
}

#[cfg(test)]
mod tests;
