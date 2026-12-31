//! 국내 시장 요청이 공유하는 입력 검증

use crate::{ClientError, market::validation::integer_limit};

pub fn required_choice(v: &str, allowed: &[&str]) -> Result<(), ClientError> {
    if !allowed.contains(&v) {
        return Err(ClientError::InvalidRequest("undocumented required filter"));
    }
    Ok(())
}

// 국내 필수 정수에도 선택 정수와 같은 범위 적용
pub fn required_integer(v: &str, max: u32) -> Result<(), ClientError> {
    integer_limit(Some(v), max)
}

// 바이트 길이 상한 안에서 빈 문자열과 공백만 있는 값 허용
// 그 외에는 숫자 형식과 지정된 상한 검사
pub fn blank_numeric(v: &str, max: Option<u32>, length: usize) -> Result<(), ClientError> {
    if v.len() > length {
        return Err(ClientError::InvalidRequest(
            "numeric filter exceeds documented format",
        ));
    }
    if v.trim().is_empty() {
        return Ok(());
    }
    if !v.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ClientError::InvalidRequest(
            "numeric filter exceeds documented format",
        ));
    }
    if let Some(max) = max {
        required_integer(v, max)?;
    }
    Ok(())
}

// ka10046·ka10047·ka90008은 길이 6과 접미사를 함께 제시하며 서버 수용 여부는 미확인
// 여섯 자리 기본 코드에 접미사를 붙이면 `_NX`와 `_AL`만 허용
pub fn domestic_stock_with_suffix(code: &str) -> Result<(), ClientError> {
    let base = code
        .strip_suffix("_NX")
        .or_else(|| code.strip_suffix("_AL"))
        .unwrap_or(code);
    if base.len() != 6 || !base.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ClientError::InvalidRequest(
            "expected six-digit stock code with optional _NX or _AL",
        ));
    }
    Ok(())
}
