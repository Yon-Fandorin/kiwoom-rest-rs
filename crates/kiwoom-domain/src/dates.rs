//! 조회 계약이 공유하는 `YYYYMMDD` 날짜와 기간 순서 검사

use chrono::NaiveDate;
use serde::{Deserialize, Serialize};

use crate::ClientError;

/// 달력에 존재하는 날짜를 검증하고 `YYYYMMDD` 원문으로 직렬화하는 값
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "String", into = "String")]
pub struct BrokerDate(String);

impl BrokerDate {
    /// 원문을 바꾸지 않고 브로커 날짜 생성
    ///
    /// # Errors
    ///
    /// ASCII 숫자 8자리가 아니거나 달력에 없는 날짜면 거부
    pub fn new(value: &str) -> Result<Self, ClientError> {
        Self::try_from(value.to_owned())
    }
}

impl TryFrom<String> for BrokerDate {
    type Error = ClientError;
    fn try_from(s: String) -> Result<Self, Self::Error> {
        parse_date(&s)?;
        Ok(Self(s))
    }
}

impl From<BrokerDate> for String {
    fn from(d: BrokerDate) -> Self {
        d.0
    }
}

/// 기간 계산에 사용할 `YYYYMMDD` 달력 날짜
///
/// # Errors
///
/// ASCII 숫자 8자리가 아니거나 달력에 없는 날짜는 거부
pub fn parse_date(value: &str) -> Result<NaiveDate, ClientError> {
    let invalid = ClientError::InvalidRequest("date must be YYYYMMDD");
    if value.len() != 8 || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(invalid);
    }
    NaiveDate::parse_from_str(value, "%Y%m%d").map_err(|_| invalid)
}

pub fn validate_dates(start: &BrokerDate, end: &BrokerDate) -> Result<(), ClientError> {
    if start.0 > end.0 {
        return Err(ClientError::InvalidRequest("start date after end date"));
    }
    Ok(())
}
