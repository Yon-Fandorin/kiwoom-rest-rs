//! 여러 조회·주문 계약이 공유하는 종목코드 제약

use crate::ClientError;

pub const GOLD_SYMBOLS: &[&str] = &["M04020000", "M04020100"];

/// 길이와 설명이 모두 6자리인 국내 종목코드 검사
///
/// # Errors
///
/// 공백뿐이거나 문자 수가 6이 아니면 오류 반환
pub fn validate_stock_code(value: &str) -> Result<(), ClientError> {
    if value.trim().is_empty() || value.chars().count() != 6 {
        return Err(ClientError::InvalidRequest(
            "stock code must be six characters",
        ));
    }
    Ok(())
}
