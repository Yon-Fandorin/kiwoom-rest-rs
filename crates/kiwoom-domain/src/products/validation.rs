//! 상품 요청이 공유하는 길이·코드·종목 검증

use crate::ClientError;

pub fn required(v: &str, max: usize) -> Result<(), ClientError> {
    if v.trim().is_empty() || v.len() > max {
        return Err(ClientError::InvalidRequest(
            "required field empty or exceeds documented length",
        ));
    }
    Ok(())
}

pub fn code(v: &str, allowed: &[&str]) -> Result<(), ClientError> {
    if !allowed.contains(&v) {
        return Err(ClientError::InvalidRequest("undocumented code"));
    }
    Ok(())
}

pub fn stock(v: &str) -> Result<(), ClientError> {
    if v.len() != 6 || !v.bytes().all(|x| x.is_ascii_alphanumeric()) {
        return Err(ClientError::InvalidRequest(
            "stock code must contain six ASCII alphanumeric characters",
        ));
    }
    Ok(())
}

pub fn digits(v: &str, max: usize) -> Result<(), ClientError> {
    required(v, max)?;
    if !v.bytes().all(|x| x.is_ascii_digit()) {
        return Err(ClientError::InvalidRequest("numeric code expected"));
    }
    Ok(())
}
