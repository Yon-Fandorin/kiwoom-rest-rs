//! 분석 요청 필드의 길이·선택 코드·날짜 검증

use serde::Serialize;
use serde_json::Value;

use crate::{ClientError, dates::BrokerDate};

// ka10038·ka10040·ka10042·ka10053 표에 길이 6과 거래소 접미사를 함께 명시
// 해당 API에 한해 6자리 숫자 뒤에 _NX 또는 _AL 허용
pub fn field_guard(
    id: &str,
    field: &str,
    value: &str,
    maximum: usize,
    codes: &[&str],
    date: bool,
) -> Result<(), ClientError> {
    if matches!(id, "ka10038" | "ka10040" | "ka10042" | "ka10053")
        && field == "stk_cd"
        && let Some(base) = value
            .strip_suffix("_NX")
            .or_else(|| value.strip_suffix("_AL"))
        && base.len() == 6
        && base.bytes().all(|byte| byte.is_ascii_digit())
    {
        return Ok(());
    }

    guard(value, maximum, codes, date)?;
    if id == "ka20068" && field == "stk_cd" && value.chars().count() != maximum {
        return Err(ClientError::InvalidRequest(
            "stock code must be six characters",
        ));
    }

    Ok(())
}

pub fn guard(value: &str, maximum: usize, codes: &[&str], date: bool) -> Result<(), ClientError> {
    if (value.trim().is_empty() && !codes.contains(&""))
        || (codes.is_empty() && value.chars().count() > maximum)
    {
        return Err(ClientError::InvalidRequest(
            "missing or overlong analytics field",
        ));
    }

    if !codes.is_empty() && !codes.contains(&value) {
        return Err(ClientError::InvalidRequest("undocumented analytics code"));
    }

    if date {
        BrokerDate::new(value)?;
    }

    Ok(())
}

// 개별 필드 검증을 마친 요청에서 전송 키를 기준으로 날짜·조회 단위·순위 관계 검사
pub fn validate_relations(id: &str, request: &impl Serialize) -> Result<(), ClientError> {
    let value = serde_json::to_value(request)
        .map_err(|_| ClientError::InvalidRequest("analytics serialization failed"))?;
    let field = |name: &str| value.get(name).and_then(Value::as_str);

    for (start, end) in [("strt_dt", "end_dt"), ("st_dt", "ed_dt")] {
        if let (Some(start), Some(end)) = (field(start), field(end))
            && start > end
        {
            return Err(ClientError::InvalidRequest("start date after end date"));
        }
    }

    let has_range = field("strt_dt").is_some() && field("end_dt").is_some();
    let needs_range = (id == "ka10131" && field("dt") == Some("0"))
        || (id == "ka10042" && field("qry_dt_tp") == Some("1"));
    if needs_range && !has_range {
        return Err(ClientError::InvalidRequest(
            "date-based query needs both dates",
        ));
    }
    if id == "ka10038" && has_range && field("dt").is_some_and(|dt| !dt.is_empty()) {
        return Err(ClientError::InvalidRequest(
            "date range requires empty or omitted dt",
        ));
    }

    if matches!(id, "usa20880" | "usa20881")
        && matches!(field("qry_tp"), Some("6" | "7"))
        && let Some(unit) = field("dt_unit_tp")
        && !matches!(unit, "5" | "6" | "7" | "8")
    {
        return Err(ClientError::InvalidRequest(
            "trading ranking unit must be minutes when specified",
        ));
    }

    let start = field("rank_strt").map(rank).transpose()?;
    let end = field("rank_end").map(rank).transpose()?;
    if let (Some(start), Some(end)) = (start, end)
        && start > end
    {
        return Err(ClientError::InvalidRequest("rank start after end"));
    }

    Ok(())
}

macro_rules! rank_limit {
    ($max:literal) => {
        const MAX_RANK: u16 = $max;
        const INVALID_RANK: &str = concat!("rank must be between zero and ", stringify!($max));
    };
}

rank_limit!(100);

fn rank(raw: &str) -> Result<u16, ClientError> {
    raw.parse::<u16>()
        .ok()
        .filter(|n| *n <= MAX_RANK)
        .ok_or(ClientError::InvalidRequest(INVALID_RANK))
}
