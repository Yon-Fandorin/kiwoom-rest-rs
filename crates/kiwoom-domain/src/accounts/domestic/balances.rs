//! 국내 계좌번호, 예수금, 자산 평가와 잔고 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    accounts::validation::{validate_field, validate_range},
};

/// [`ka00001`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka00001) 계좌번호 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka00001Request {}

impl Ka00001Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

/// [`ka00001`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka00001) 계좌번호 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka00001Response {
    #[serde(rename = "acctNo")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acct_no: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka01690`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka01690) 일별 잔고 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka01690Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub qry_dt: String,
}

impl Ka01690Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `qry_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.qry_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        Ok(())
    }
}

/// [`ka01690`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka01690) 일별 잔고 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka01690Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_evltv_prft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dbst_bal: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_stk_asst: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_wght: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub day_bal_rt: Option<Vec<Ka01690Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka01690`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka01690) 일별 잔고 수익률 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka01690Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rmnd_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_wght: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evltv_prft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_wght: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10085`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10085) 계좌 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10085Request {
    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub stex_tp: String,
}

impl Ka10085Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `stex_tp`가 0·1·2 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.stex_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1", "2"])?;
        Ok(())
    }
}

/// [`ka10085`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10085) 계좌 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10085Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_prft_rt: Option<Vec<Ka10085Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10085`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10085) 계좌 수익률 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10085Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rmnd_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sel_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setl_remn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub clrn_alow_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expr_dt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00001`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00001) 예수금 상세 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00001Request {
    /// 최대 1바이트 · 허용값: `2`, `3`
    pub qry_tp: String,
}

impl Kt00001Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `qry_tp`가 2나 3이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.qry_tp.as_str();
        validate_field(value, true, 1, "", &["2", "3"])?;
        Ok(())
    }
}

/// [`kt00001`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00001) 예수금 상세 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00001Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bncr_profa_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nxdy_bncr_sell_exct: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_stk_krw_repl_set_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnta_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnt_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_grnt_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncl_stk_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shrts_prica: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_set_grnta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chck_ina_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_chck_ina_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnt_ruse: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub knx_asset_evltv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elwdpst_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_ls_rght_frcs_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lvlh_join_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lvlh_trns_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remn_repl_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trst_remn_repl_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bncr_remn_repl_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnta_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnt_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub add_grnt_repl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rght_repl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pymn_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wrap_pymn_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bncr_buy_alowa: Option<String>,
    #[serde(rename = "20stk_ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_20stk_ord_alow_amt: Option<String>,
    #[serde(rename = "30stk_ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_30stk_ord_alow_amt: Option<String>,
    #[serde(rename = "40stk_ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_40stk_ord_alow_amt: Option<String>,
    #[serde(rename = "100stk_ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_100stk_ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_uncla_dlfe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_uncla_tot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int_npay: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub int_npay_amt_dlfe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub int_npay_amt_tot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loana_dlfe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loan_tot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nrpy_loan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_sum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ls_sum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnt_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdstrm_usfe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub min_ord_alow_yn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_remn_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpst_grntl_remn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_grntl_remn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_slby_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_buy_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_out_rep_mor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_sel_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_pymn_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_slby_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_buy_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_out_rep_mor: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_sel_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_pymn_alow_amt: Option<String>,
    #[serde(rename = "50stk_ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_50stk_ord_alow_amt: Option<String>,
    #[serde(rename = "60stk_ord_alow_amt")]
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub field_60stk_ord_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_entr_prst: Option<Vec<Kt00001Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00001`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00001) 예수금 상세 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00001Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_krw_repl_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_trst_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pymn_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pymn_alow_amt_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_alow_amt_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_ch_uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dly_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d3_fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d4_fx_entr: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00002`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00002) 일별 추정 예탁자산 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00002Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub start_dt: String,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub end_dt: String,
}

impl Kt00002Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// 시작일·종료일이 유효한 `YYYYMMDD` 날짜가 아니거나 시작일이 종료일보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.start_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        let value = self.end_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        validate_range(Some(self.start_dt.as_str()), Some(self.end_dt.as_str()))?;
        Ok(())
    }
}

/// [`kt00002`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00002) 일별 추정 예탁자산 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00002Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub daly_prsm_dpst_aset_amt_prst: Option<Vec<Kt00002Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00002`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00002) 일별 추정 예탁자산 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00002Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grnt_use_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_loan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ls_grnt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prsm_dpst_aset_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prsm_dpst_aset_amt_bncr_skip: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00003`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00003) 추정 자산 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00003Request {
    /// 최대 1바이트 · 허용값: `0`, `1`
    pub qry_tp: String,
}

impl Kt00003Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `qry_tp`가 0이나 1이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.qry_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1"])?;
        Ok(())
    }
}

/// [`kt00003`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00003) 추정 자산 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00003Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prsm_dpst_aset_amt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00004`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00004) 계좌 평가 현황 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00004Request {
    /// 최대 1바이트 · 허용값: `0`, `1`
    pub qry_tp: String,

    /// 최대 6바이트 · 허용값: `KRX`, `NXT`
    pub dmst_stex_tp: String,
}

impl Kt00004Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `qry_tp`가 0·1 이외의 값이거나 `dmst_stex_tp`가 KRX·NXT 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.qry_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1"])?;
        let value = self.dmst_stex_tp.as_str();
        validate_field(value, true, 6, "", &["KRX", "NXT"])?;
        Ok(())
    }
}

/// [`kt00004`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00004) 계좌 평가 현황 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00004Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub brch_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_est_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aset_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pur_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prsm_dpst_aset_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_grnt_sella: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_lspft_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invt_bsamt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lspft_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_lspft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lspft2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lspft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_lspft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lspft_ratio: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lspft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_acnt_evlt_prst: Option<Vec<Kt00004Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00004`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00004) 계좌 평가 현황 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00004Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rmnd_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setl_remn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_buyq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_sellq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_buyq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sellq: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00005`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00005) 체결 잔고 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00005Request {
    /// 최대 6바이트 · 허용값: `KRX`, `NXT`
    pub dmst_stex_tp: String,
}

impl Kt00005Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `dmst_stex_tp`가 KRX나 NXT가 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.dmst_stex_tp.as_str();
        validate_field(value, true, 6, "", &["KRX", "NXT"])?;
        Ok(())
    }
}

/// [`kt00005`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00005) 체결 잔고 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00005Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr_d1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr_d2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pymn_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncl_stk_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rght_repl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int_npay_gold: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nrpy_loan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repl_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_buy_tot_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt_tot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_tot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_re_buy_alowa: Option<String>,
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
    pub crd_loan_tot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_loan_ls_tot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_grnt_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpst_grnt_use_amt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub grnt_loan_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cntr_remn: Option<Vec<Kt00005Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00005`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00005) 체결 잔고 조회 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00005Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expr_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setl_remn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evltv_prft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00016`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00016) 일별 계좌 수익률 상세 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00016Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub fr_dt: String,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub to_dt: String,
}

impl Kt00016Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// 시작일·종료일이 유효한 `YYYYMMDD` 날짜가 아니거나 시작일이 종료일보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.fr_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        let value = self.to_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        validate_range(Some(self.fr_dt.as_str()), Some(self.to_dt.as_str()))?;
        Ok(())
    }
}

/// [`kt00016`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00016) 일별 계좌 수익률 상세 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00016Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mang_empno: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mngr_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dept_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entr_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scrt_evlt_amt_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub scrt_evlt_amt_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ls_grnt_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ls_grnt_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_loan_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_loan_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_uncla_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_uncla_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_asgna_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_asgna_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ls_evlta_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ls_evlta_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rght_evlta_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rght_evlta_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_amt_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_amt_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loana_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loana_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int_npay_gold_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int_npay_gold_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_amt_fr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_amt_to: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invt_bsamt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evltv_prft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tern_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub termin_tot_trns: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub termin_tot_pymn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub termin_tot_inq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub termin_tot_outq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub futr_repl_sella: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trst_repl_sella: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00017`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00017) 계좌별 당일 현황 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00017Request {}

impl Kt00017Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

/// [`kt00017`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00017) 계좌별 당일 현황 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00017Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int_npay_gold: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gnrl_stk_evlt_amt_d2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dpst_grnt_use_amt_d2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_stk_evlt_amt_d2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_loan_d2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_loan_evlta_d2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_ls_grnt_d2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_ls_evlta_d2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ina_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub outq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_pur_cptal_loan_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rp_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bd_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub elsevlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_int_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sel_prica_grnt_loan_int_amt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvida_amt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00018`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00018) 계좌 평가 잔고 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00018Request {
    /// 최대 1바이트 · 허용값: `1`, `2`
    pub qry_tp: String,

    /// 최대 6바이트 · 허용값: `KRX`, `NXT`
    pub dmst_stex_tp: String,
}

impl Kt00018Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `qry_tp`가 1·2 이외의 값이거나 `dmst_stex_tp`가 KRX·NXT 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.qry_tp.as_str();
        validate_field(value, true, 1, "", &["1", "2"])?;
        let value = self.dmst_stex_tp.as_str();
        validate_field(value, true, 6, "", &["KRX", "NXT"])?;
        Ok(())
    }
}

/// [`kt00018`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00018) 계좌 평가 잔고 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00018Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pur_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_evlt_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prsm_dpst_aset_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_loan_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_crd_loan_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_crd_ls_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_evlt_remn_indv_tot: Option<Vec<Kt00018Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00018`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00018) 계좌 평가 잔고 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00018Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evltv_prft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_close_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rmnd_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_able_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_buyq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_sellq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_buyq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sellq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pur_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sum_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poss_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_loan_dt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
