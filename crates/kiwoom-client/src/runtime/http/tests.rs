use chrono::{DateTime, Utc};

use super::retry_seconds;

#[test]
fn all_http_date_forms_and_fractional_waits_are_supported() {
    for date in [
        "Sun, 06 Nov 1994 08:49:37 GMT",
        "Sunday, 06-Nov-94 08:49:37 GMT",
        "Sun Nov  6 08:49:37 1994",
    ] {
        assert_eq!(retry_seconds(date), Some(0), "HTTP 날짜 {date}");
    }
    assert_eq!(retry_seconds("Sun, 99 Nov 1994 08:49:37 GMT"), None);
    // 초 단위 HTTP 날짜까지 남은 소수초도 올려서 표시
    let before = Utc::now().timestamp();
    let target = before + 120;
    let date = DateTime::from_timestamp_secs(target).unwrap();
    let seconds = retry_seconds(&date.format("%a, %d %b %Y %H:%M:%S GMT").to_string()).unwrap();
    let after = Utc::now().timestamp();
    assert!(((target - after) as u64..=120).contains(&seconds));
}
