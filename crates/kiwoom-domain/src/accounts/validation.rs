//! 국내·미국 계좌 요청이 공유하는 필드·조회 기간 검증

use chrono::NaiveDate;

use crate::ClientError;

// 필수 값, 길이, 선택값, 날짜 오류의 우선순위를 보존하기 위해 검사 순서 유지
pub fn validate_field(
    value: &str,
    required: bool,
    max: usize,
    format: &str,
    choices: &[&str],
) -> Result<(), ClientError> {
    if required && value.trim().is_empty() {
        return Err(ClientError::InvalidRequest(
            "required account field is empty",
        ));
    }
    if max != 0 && value.len() > max {
        return Err(ClientError::InvalidRequest(
            "account field exceeds documented length",
        ));
    }
    if !choices.is_empty() && !choices.contains(&value) {
        return Err(ClientError::InvalidRequest(
            "unsupported documented account selector",
        ));
    }
    if !format.is_empty() && !value.is_empty() {
        let valid = match format {
            "day" => {
                value.len() == 8
                    && value.bytes().all(|b| b.is_ascii_digit())
                    && NaiveDate::parse_from_str(value, "%Y%m%d").is_ok()
            },
            "month" => {
                value.len() == 6
                    && value.bytes().all(|b| b.is_ascii_digit())
                    && NaiveDate::parse_from_str(&format!("{value}01"), "%Y%m%d").is_ok()
            },
            "year" => {
                value.len() == 4 && value.bytes().all(|b| b.is_ascii_digit()) && value != "0000"
            },
            _ => false,
        };
        if !valid {
            return Err(ClientError::InvalidRequest("invalid account date period"));
        }
    }
    Ok(())
}

/// 결제번호·주문번호의 고정 자릿수 검사
///
/// # Errors
///
/// 지정한 길이와 다르거나 ASCII 숫자 외의 문자가 있으면 오류 반환
pub fn validate_number(value: &str, digits: usize) -> Result<(), ClientError> {
    if value.len() != digits || !value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(ClientError::InvalidRequest(
            "expected a fixed-width numeric identifier",
        ));
    }
    Ok(())
}

// 시작값과 종료값이 모두 있고 둘 다 비어 있지 않을 때만 순서 비교
pub fn validate_range(start: Option<&str>, end: Option<&str>) -> Result<(), ClientError> {
    if let (Some(a), Some(b)) = (start, end)
        && !a.is_empty()
        && !b.is_empty()
        && a > b
    {
        return Err(ClientError::InvalidRequest("account start after end"));
    }
    Ok(())
}
