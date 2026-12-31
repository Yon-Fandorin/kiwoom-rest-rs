//! 주문 요청이 공유하는 길이·코드·수량·날짜 검증

use std::str::FromStr;

use rust_decimal::Decimal;

use crate::{ClientError, dates::BrokerDate};

pub fn text(value: &str, max: usize) -> Result<(), ClientError> {
    if value.trim().is_empty() || value.chars().count() > max {
        Err(ClientError::InvalidRequest(
            "required order field empty or too long",
        ))
    } else {
        Ok(())
    }
}

pub fn code(value: &str, values: &[&str]) -> Result<(), ClientError> {
    if values.contains(&value) {
        Ok(())
    } else {
        Err(ClientError::InvalidRequest("undocumented order code"))
    }
}

pub fn order_number(value: &str, digits: usize) -> Result<(), ClientError> {
    if value.len() != digits || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(ClientError::InvalidRequest("invalid order number"));
    }
    Ok(())
}

pub fn decimal(value: &str) -> Result<Decimal, ClientError> {
    Decimal::from_str(value).map_err(|_| ClientError::InvalidRequest("invalid decimal order value"))
}

pub enum OrderValue {
    Positive,
    PositiveWhole,
    NonnegativeWhole,
}

pub fn number(value: &str, rule: OrderValue) -> Result<(), ClientError> {
    // Decimal이 허용하는 부호와 구분자도 주문 원문에는 사용 불가
    if !value.bytes().all(|b| b.is_ascii_digit() || b == b'.') {
        return Err(ClientError::InvalidRequest("invalid decimal order value"));
    }

    let amount = decimal(value)?;
    let valid = match rule {
        OrderValue::Positive => amount > Decimal::ZERO,
        OrderValue::PositiveWhole => amount > Decimal::ZERO && amount.fract().is_zero(),
        OrderValue::NonnegativeWhole => amount >= Decimal::ZERO && amount.fract().is_zero(),
    };
    if !valid {
        return Err(ClientError::InvalidRequest("invalid order quantity/price"));
    }
    Ok(())
}

// 선택값은 누락과 빈 문자열을 그대로 허용
// 그 외에는 양수만 허용
pub fn optional_number(value: &Option<String>) -> Result<(), ClientError> {
    if let Some(v) = value
        && !v.is_empty()
    {
        number(v, OrderValue::Positive)?;
    }
    Ok(())
}

pub fn date(value: &str) -> Result<(), ClientError> {
    BrokerDate::new(value).map(|_| ())
}

// 예약 계약에서는 비어 있지 않은 날짜만 시작일, 종료일 순으로 검사
// 두 날짜가 모두 있으면 선후 관계 확인
pub fn reservation_dates(start: &Option<String>, end: &Option<String>) -> Result<(), ClientError> {
    for d in [start, end].into_iter().flatten() {
        if !d.is_empty() {
            date(d)?;
        }
    }
    if let (Some(s), Some(e)) = (start, end)
        && !s.is_empty()
        && !e.is_empty()
        && s > e
    {
        return Err(ClientError::InvalidRequest("reservation range reversed"));
    }
    Ok(())
}

pub const US_BUY_TYPES: &[&str] = &["00", "03", "26", "27", "30", "36", "37"];

pub const US_SELL_TYPES: &[&str] = &["00", "03", "26", "27", "30", "33", "36", "37", "35", "34"];
