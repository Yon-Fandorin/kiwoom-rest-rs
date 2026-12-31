//! 응답의 만료 문자열을 시각으로 해석하는 정책

use std::{error::Error, fmt};

use chrono::{DateTime, FixedOffset, NaiveDateTime, TimeZone, Timelike, Utc};

/// 만료 문자열을 하나의 UTC 시각으로 해석할 수 없을 때 원문을 노출하지 않는 오류
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ExpiryInterpretationError;

impl fmt::Display for ExpiryInterpretationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("invalid token expiry")
    }
}

impl Error for ExpiryInterpretationError {}

/// 토큰 갱신 시점을 판단할 수 있도록 발급 응답의 `expires_dt`를 UTC로 해석하는 정책
pub trait ExpiryInterpreter: Send + Sync {
    /// 발급 응답의 만료 시각을 UTC로 변환
    ///
    /// # Errors
    ///
    /// 지정한 형식과 시간대로 해석할 수 없는 값
    fn interpret(&self, raw_expires_dt: &str) -> Result<DateTime<Utc>, ExpiryInterpretationError>;
}

/// 공개 예제에 시간대 없이 제시된 14자리 날짜·시간의 해석 정책
///
/// 호출자가 별도로 확인한 시간대 오프셋 필요
#[derive(Debug)]
pub struct CompactExpiryWithOffset {
    offset: FixedOffset,
}

impl CompactExpiryWithOffset {
    /// 시간대가 없는 만료 문자열에 적용할 고정 UTC 오프셋 지정
    pub fn new(offset: FixedOffset) -> Self {
        Self { offset }
    }
}

impl ExpiryInterpreter for CompactExpiryWithOffset {
    fn interpret(&self, raw: &str) -> Result<DateTime<Utc>, ExpiryInterpretationError> {
        if raw.len() != 14 || !raw.bytes().all(|byte| byte.is_ascii_digit()) {
            return Err(ExpiryInterpretationError);
        }
        let naive = NaiveDateTime::parse_from_str(raw, "%Y%m%d%H%M%S")
            .map_err(|_| ExpiryInterpretationError)?;
        // 예제와 응답 표에서 윤초 지원을 확인할 수 없어 거부
        if naive.nanosecond() != 0 {
            return Err(ExpiryInterpretationError);
        }
        self.offset
            .from_local_datetime(&naive)
            .single()
            .map(|date| date.with_timezone(&Utc))
            .ok_or(ExpiryInterpretationError)
    }
}

#[cfg(test)]
mod tests;
