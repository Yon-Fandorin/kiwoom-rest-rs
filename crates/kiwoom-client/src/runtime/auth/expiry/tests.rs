use super::*;

#[test]
fn explicit_offset_and_strict_timestamp_validation() {
    let policy = CompactExpiryWithOffset::new(FixedOffset::east_opt(9 * 3600).unwrap());
    assert_eq!(
        policy.interpret("20261012090000").unwrap(),
        Utc.with_ymd_and_hms(2026, 10, 12, 0, 0, 0).unwrap()
    );
    for raw in [
        "",
        "2026101209000",
        "202610120900000",
        "20261312090000",
        "20260230090000",
        "20261012240000",
        "20261012000060",
        "20261012T000000",
        "20261012000000Z",
        " 20261012000000",
        "２０２６１０１２００００００",
    ] {
        assert!(
            policy.interpret(raw).is_err(),
            "잘못된 만료 시각을 허용함 {raw:?}"
        );
    }
}
