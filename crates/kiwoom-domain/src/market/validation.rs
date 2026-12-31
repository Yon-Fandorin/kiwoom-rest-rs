//! 국내·미국 시장 요청이 공유하는 입력 검증

use crate::ClientError;

// 공백뿐인 값도 빈 종목코드로 간주해 거부
pub fn nonempty(s: &str) -> Result<(), ClientError> {
    if s.trim().is_empty() {
        return Err(ClientError::InvalidRequest("empty stock code"));
    }
    Ok(())
}

// 기존 계약에 따라 바이트 수 대신 문자 수로 길이 상한 검사
pub fn bounded(s: &str, max: usize) -> Result<(), ClientError> {
    nonempty(s)?;
    if s.chars().count() > max {
        return Err(ClientError::InvalidRequest(
            "stock code exceeds documented length",
        ));
    }
    Ok(())
}

// 선택 필드는 생략 가능
// 값을 지정하면 열거된 문자열만 허용
pub fn choice(v: &Option<String>, allowed: &[&str]) -> Result<(), ClientError> {
    if v.as_ref().is_some_and(|s| !allowed.contains(&s.as_str())) {
        return Err(ClientError::InvalidRequest("undocumented filter value"));
    }
    Ok(())
}

// 정수 조건은 생략할 수 있지만 빈 문자열은 거부
pub fn integer_limit(v: Option<&str>, max: u32) -> Result<(), ClientError> {
    if let Some(s) = v
        && (s.is_empty()
            || !s.bytes().all(|b| b.is_ascii_digit())
            || s.parse::<u32>().map_or(true, |n| n > max))
    {
        return Err(ClientError::InvalidRequest(
            "filter integer outside documented range",
        ));
    }
    Ok(())
}
