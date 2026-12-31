//! 미국주식 조건 조회가 공유하는 십진수 필터 검증

use rust_decimal::Decimal;

use crate::ClientError;

// 가격 범위의 양 끝값 모두 정확히 표현할 수 있는 십진수만 허용
// 음수는 거부
pub fn nonnegative_price(v: &Option<String>) -> Result<(), ClientError> {
    if let Some(s) = v {
        let n = Decimal::from_str_exact(s)
            .map_err(|_| ClientError::InvalidRequest("invalid price filter"))?;
        if n < Decimal::ZERO {
            return Err(ClientError::InvalidRequest("negative price filter"));
        }
    }
    Ok(())
}

// 표현 가능한 정밀도만 허용
// 반올림 없이 상한과 비교
pub fn decimal_limit(v: &Option<String>, max: &str) -> Result<(), ClientError> {
    if let Some(s) = v {
        let n = Decimal::from_str_exact(s)
            .map_err(|_| ClientError::InvalidRequest("invalid decimal filter"))?;
        let max = Decimal::from_str_exact(max)
            .map_err(|_| ClientError::InvalidRequest("invalid decimal limit"))?;
        if n < Decimal::ZERO || n > max {
            return Err(ClientError::InvalidRequest(
                "decimal filter outside documented maximum",
            ));
        }
    }
    Ok(())
}
