//! 미국주식 환전 실행 계약

use std::collections::BTreeMap;

use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

use super::validation::{code, decimal, text};
use crate::ClientError;

request!(
    /// [`ust31302`](https://openapi.kiwoom.com/guide/apiGuideContents/41/ust31302) 환전 신청 요청
    Ust31302Request {
        exch_tp: 1,
        fc_exmn_amt: 12;
    }
    /// 환전 구분이 1·2 이외의 값이거나 금액을 양의 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Ust31302Request| {
        code(&r.exch_tp, &["1", "2"])?;
        if decimal(&r.fc_exmn_amt)? <= Decimal::ZERO {
            return Err(ClientError::InvalidRequest("invalid order quantity/price"));
        }
        Ok(())
    }
);

response!(
    /// [`ust31302`](https://openapi.kiwoom.com/guide/apiGuideContents/41/ust31302) 환전 신청 응답
    Ust31302Response {
        sell_aplc_exrt,
        buy_aplc_exrt,
        aplc_exrt,
        entra_prerm,
        ch_uncla_prerm,
        etc_loana_prerm,
        entra_nowrm,
        ch_uncla_nowrm,
        etc_loana_nowrm,
        krw_exmn_alow_amt,
        ch_uncl_rpym_amt,
        ch_uncl_dlfe,
        etc_loan_npay_rpym_amt,
        etc_loan_npay_dlfe,
        fc_entra_prerm,
        fc_ch_uncla_prerm,
        fc_etc_loana_prerm,
        fc_entra_nowrm,
        fc_ch_uncla_nowrm,
        fc_etc_loana_nowrm,
        fc_exmn_alow_amt,
        fc_ch_uncl_rpym_amt,
        fc_ch_uncl_dlfe,
        fc_etc_loan_npay_rpym_amt,
        fc_etc_loan_npay_dlfe,
        krw_exmn_amt,
        sell_fc_amt,
        buy_fc_amt
    }
);
