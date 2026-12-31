//! 미국주식 투자 정보 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::code;
use crate::ClientError;

/// [`usa24300`](https://openapi.kiwoom.com/guide/apiGuideContents/37/usa24300) 미국 주식·ETF 리서치 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa24300Request {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qry_tp: Option<String>,
}

impl Usa24300Request {
    /// 입력한 리서치 조회 구분 검사
    ///
    /// # Errors
    ///
    /// 지정한 `qry_tp`가 0이나 1이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(v) = &self.qry_tp {
            code(v, &["0", "1"])?;
        }
        Ok(())
    }
}

fields!(
    /// [`usa24300`](https://openapi.kiwoom.com/guide/apiGuideContents/37/usa24300) 미국 주식·ETF 리서치 응답 행
    Usa24300Row {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty
    }
);

response!(
    /// [`usa24300`](https://openapi.kiwoom.com/guide/apiGuideContents/37/usa24300) 미국 주식·ETF 리서치 응답
    Usa24300Response {} result_list:Usa24300Row
);
