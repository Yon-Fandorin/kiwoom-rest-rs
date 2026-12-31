//! 차트·업종 요청 필드의 길이·선택 코드·날짜 검증

use crate::{ClientError, dates::parse_date};

pub fn check_field(
    value: Option<&str>,
    required: bool,
    max: usize,
    allowed: &[&str],
    date: bool,
) -> Result<(), ClientError> {
    let Some(value) = value else {
        return if required {
            Err(ClientError::InvalidRequest("missing required chart field"))
        } else {
            Ok(())
        };
    };
    if required && value.trim().is_empty() {
        return Err(ClientError::InvalidRequest("empty required chart field"));
    }
    if max > 0 && value.chars().count() > max {
        return Err(ClientError::InvalidRequest(
            "chart field exceeds documented length",
        ));
    }
    if !allowed.is_empty() && !allowed.contains(&value) {
        return Err(ClientError::InvalidRequest(
            "unsupported documented chart code",
        ));
    }
    if date && parse_date(value).is_err() {
        return Err(ClientError::InvalidRequest("chart date must be YYYYMMDD"));
    }
    Ok(())
}
