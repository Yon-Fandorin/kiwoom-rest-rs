use std::collections::BTreeSet;

use super::*;
use crate::ws::{conditions, realtime};

#[test]
fn registry_and_inventory_have_exactly_same_current_contracts() {
    let inventory: serde_json::Value =
        serde_json::from_str(include_str!("../../api-inventory.json")).unwrap();
    let http: Vec<_> = http_contracts().collect();
    let http_ids: BTreeSet<_> = http.iter().map(|p| p.0).collect();
    assert_eq!(http.len(), http_ids.len());
    assert_eq!(http.len(), 346);
    let ws_ids: BTreeSet<_> = conditions::CONTRACT_IDS
        .iter()
        .chain(realtime::CONTRACT_IDS.iter())
        .copied()
        .collect();
    assert_eq!(ws_ids.len(), 31);
    assert!(http_ids.is_disjoint(&ws_ids));
    let known: BTreeSet<_> = http_ids.union(&ws_ids).copied().collect();
    let listed: BTreeSet<_> = inventory["entries"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| e["id"].as_str().unwrap())
        .collect();
    assert_eq!(known, listed);
    for e in inventory["entries"].as_array().unwrap() {
        let id = e["id"].as_str().unwrap();
        assert_eq!(e["status"], "typed_mock_tested", "{id}");
        assert_eq!(e["live_verified"], false, "{id}");
        // 식별자 집합이 같아도 항목별 전송 방식이나 안전 분류가 다르면 실패
        let expected_safety = if http_ids.contains(id) {
            assert_eq!(e["transport"], "http", "{id}");
            let path = http.iter().find(|p| p.0 == id).unwrap().1;
            if financial_write_pair(id, path) {
                "mutation"
            } else if id.starts_with("au") {
                "oauth"
            } else {
                "read_only"
            }
        } else {
            assert!(ws_ids.contains(id), "{id}");
            assert_eq!(e["transport"], "websocket", "{id}");
            "read_only"
        };
        assert_eq!(e["safety"], expected_safety, "{id}");
    }
    for (id, path) in orders::WRITE_CONTRACTS {
        assert!(!read_only_pair(id, path), "{id} {path}");
    }
    for (id, path) in orders::READ_CONTRACTS {
        assert!(read_only_pair(id, path), "{id} {path}");
    }
    assert!(!read_only_pair("au10001", "/oauth2/token"));
    assert!(!implemented_pair("kt10000", "/api/us/ordr"));
}
