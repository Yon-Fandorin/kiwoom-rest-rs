//! 환전 예상 금액과 현재 고시 환율 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{code, required};
use crate::ClientError;

/// [`ust31300`](https://openapi.kiwoom.com/guide/apiGuideContents/41/ust31300) 환전 예상 금액 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust31300Request {
    pub exch_tp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fc_exmn_amt: Option<String>,
}

impl Ust31300Request {
    /// 환전 구분과 입력한 금액의 표기 검사
    ///
    /// # Errors
    ///
    /// - `exch_tp`가 1·2 이외의 값이거나 지정한 `fc_exmn_amt`가 12바이트를 넘으면 거부
    /// - 금액에 ASCII 숫자로 된 정수부가 없거나 소수점 뒤에 숫자가 없거나 그 외 문자가 있어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        code(&self.exch_tp, &["1", "2"])?;
        if let Some(v) = &self.fc_exmn_amt {
            amount(v)?;
        }
        Ok(())
    }
}

// 현재 환율과 가용성만 나타내는 필드
// 이 필드로 과거 원장 환율을 확정하지 않음
fields!(
    /// [`ust31300`](https://openapi.kiwoom.com/guide/apiGuideContents/41/ust31300) 환전 예상 금액 응답
    Ust31300Response {
        sell_aplc_exrt,
        buy_aplc_exrt,
        aplc_exrt,
        sell_crnc_entra_nowrm,
        sell_crnc_ch_uncla_nowrm,
        sell_crnc_etc_loana_nowrm,
        sell_crnc_exmn_alow_amt,
        buy_crnc_entra_nowrm,
        buy_crnc_ch_uncla_nowrm,
        buy_crnc_etc_loana_nowrm,
        buy_crnc_exmn_alow_amt,
        krw_uncl_amt,
        sell_expc_amt,
        buy_expc_amt
    }
);

request!(
    /// [`ust31301`](https://openapi.kiwoom.com/guide/apiGuideContents/41/ust31301) 환율 조회 요청
    Ust31301Request {
        exch_tp: String
    }
    /// 환전 구분이 1이나 2가 아니면 거부
    r {
        code(&r.exch_tp, &["1", "2"])?;
    }
);

fields!(
    /// [`ust31301`](https://openapi.kiwoom.com/guide/apiGuideContents/41/ust31301) 환율 조회 응답
    Ust31301Response {
        sell_aplc_exrt,
        buy_aplc_exrt,
        aplc_exrt,
        exrt_tp_nm,
        spcl_bf_exrt,
        exrt_spcl_rt
    }
);

fn amount(v: &str) -> Result<(), ClientError> {
    required(v, 12)?;
    let mut split = v.split('.');
    let integer = split.next().unwrap_or("");
    let fractional = split.next();
    if integer.is_empty()
        || !integer.bytes().all(|b| b.is_ascii_digit())
        || fractional.is_some_and(|f| f.is_empty() || !f.bytes().all(|b| b.is_ascii_digit()))
        || split.next().is_some()
    {
        return Err(ClientError::InvalidRequest(
            "amount must be an unsigned decimal string",
        ));
    }
    Ok(())
}
