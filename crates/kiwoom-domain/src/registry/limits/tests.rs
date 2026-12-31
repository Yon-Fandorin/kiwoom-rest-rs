use std::collections::BTreeSet;

use super::*;
use crate::registry::implemented_id;

// 한도 목록의 미등록 ID와 목록 내부·목록 간 중복 검사
#[test]
fn limited_ids_are_registered_and_listed_once() {
    let mut seen = BTreeSet::new();
    for id in ONE_PER_SECOND.iter().chain(THREE_PER_SECOND) {
        assert!(implemented_id(id), "{id}");
        assert!(seen.insert(id), "중복 TR {id}");
    }
}

// 가이드의 HTTP 한도 표기 여섯 종류를 대표 TR로 확인
#[test]
fn published_wording_maps_to_limits() {
    for (id, calls) in [
        // 피크타임 구분 없이 초당 1회, 3회, 5회
        ("kt00018", 1),
        ("ust31302", 1),
        ("ka10081", 3),
        ("ka10001", 5),
        ("au10001", 5),
        ("ust31300", 5),
        ("ust31301", 5),
        // 평시 초당 5회 또는 10회, 피크타임 초당 3회
        ("ust21100", 3),
        ("ust20000", 3),
    ] {
        assert_eq!(
            published_limits(id),
            [CallLimit {
                calls,
                window: Duration::from_secs(1)
            }],
            "{id}"
        );
    }

    // 분당 5회와 피크타임 초당 3회를 동시에 적용
    assert_eq!(
        published_limits("usa10099"),
        [
            CallLimit {
                calls: 3,
                window: Duration::from_secs(1)
            },
            CallLimit {
                calls: 5,
                window: Duration::from_secs(60)
            }
        ]
    );
}
