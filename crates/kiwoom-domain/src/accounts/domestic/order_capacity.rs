//! 국내 주문 가능 금액·수량과 증거금 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ClientError, accounts::validation::validate_field};

/// [`kt00010`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00010) 주문·인출 가능 금액 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00010Request {
    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io_amt: Option<String>,

    /// 최대 12바이트
    pub stk_cd: String,

    /// 최대 1바이트 · 허용값: `1`, `2`
    pub trde_tp: String,

    /// 최대 10바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_qty: Option<String>,

    /// 최대 10바이트
    pub uv: String,

    /// 최대 10바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exp_buy_unp: Option<String>,
}

impl Kt00010Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 종목코드나 `uv`가 비었거나 공백뿐이거나 `trde_tp`가 1·2 이외의 값이면 거부
    /// - 종목코드·`io_amt`는 12바이트, `trde_qty`·`uv`·`exp_buy_unp`는 10바이트 초과 시 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.io_amt {
            validate_field(value, false, 12, "", &[])?;
        }
        let value = self.stk_cd.as_str();
        validate_field(value, true, 12, "", &[])?;
        let value = self.trde_tp.as_str();
        validate_field(value, true, 1, "", &["1", "2"])?;
        if let Some(value) = &self.trde_qty {
            validate_field(value, false, 10, "", &[])?;
        }
        let value = self.uv.as_str();
        validate_field(value, true, 10, "", &[])?;
        if let Some(value) = &self.exp_buy_unp {
            validate_field(value, false, 10, "", &[])?;
        }
        Ok(())
    }
}

/// [`kt00010`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00010) 주문·인출 가능 금액 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00010Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_20ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_20ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_30ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_30ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_40ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_40ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_50ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_50ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_60ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_60ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_rdex_60ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_rdex_60ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_100ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_100ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_reu_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_reu_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_pos_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wthd_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nxdy_wthd_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_rdex_aplc_tp: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00011`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00011) 증거금률별 주문 가능 수량 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00011Request {
    /// 최대 12바이트
    pub stk_cd: String,

    /// 최대 10바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uv: Option<String>,
}

impl Kt00011Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 종목코드가 비었거나 공백뿐이거나 12바이트를 넘으면 거부
    /// - 지정한 `uv`가 10바이트를 넘어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.stk_cd.as_str();
        validate_field(value, true, 12, "", &[])?;
        if let Some(value) = &self.uv {
            validate_field(value, false, 10, "", &[])?;
        }
        Ok(())
    }
}

/// [`kt00011`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00011) 증거금률별 주문 가능 수량 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00011Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_profa_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aplc_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_20ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_20ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_20pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_20tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_30ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_30ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_30pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_30tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_40ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_40ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_40pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_40tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_50ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_50ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_50pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_50tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_60ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_60ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_60pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_60tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_100ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_100ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_100pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_100tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_pos_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_alowa: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00012`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00012) 신용 보증금률별 주문 가능 수량 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00012Request {
    /// 최대 12바이트
    pub stk_cd: String,

    /// 최대 10바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uv: Option<String>,
}

impl Kt00012Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 종목코드가 비었거나 공백뿐이거나 12바이트를 넘으면 거부
    /// - 지정한 `uv`가 10바이트를 넘어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.stk_cd.as_str();
        validate_field(value, true, 12, "", &[])?;
        if let Some(value) = &self.uv {
            validate_field(value, false, 10, "", &[])?;
        }
        Ok(())
    }
}

/// [`kt00012`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00012) 신용 보증금률별 주문 가능 수량 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00012Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_assr_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_assr_rt_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_30ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_30ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_30pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_30tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_40ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_40ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_40pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_40tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_50ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_50ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_50pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_50tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_60ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_60ord_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_60pred_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub assr_60tdy_reu_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_pos_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub out_pos_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_qty: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00013`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00013) 증거금 세부 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00013Request {}

impl Kt00013Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

/// [`kt00013`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00013) 증거금 세부 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00013Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_reu_objt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_reu_use_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_reu_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_reu_lmtt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_reu_alowa_fin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_reu_objt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_reu_use_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_reu_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_reu_lmtt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_reu_alowa_fin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_pos_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_use_lmtt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_pos_ch_fin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_amt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_pos_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_use_lmtt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub use_pos_repl_fin: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnta_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnta_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnt_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnt_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ls_grnt_reu_gold: Option<String>,
    #[serde(rename = "20ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_20ord_alow_amt: Option<String>,
    #[serde(rename = "30ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_30ord_alow_amt: Option<String>,
    #[serde(rename = "40ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_40ord_alow_amt: Option<String>,
    #[serde(rename = "50ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_50ord_alow_amt: Option<String>,
    #[serde(rename = "60ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_60ord_alow_amt: Option<String>,
    #[serde(rename = "100ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_100ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_crd_rpya_loss_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_crd_rpya_loss_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_ls_rpya_loss_repl_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_ls_rpya_loss_repl_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_repl_amt_spg_use_skip: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_repl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_repl_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_ord_repl_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_ord_repl_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_repl_conv_gold: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_alowa_2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_repl_lck_gold: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_repl_lck_gold: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_ord_alow_repla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_ord_alow_repla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2vexct_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2ch_ord_alow_amt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
