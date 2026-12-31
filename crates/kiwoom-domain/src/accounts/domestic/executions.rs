//! 국내 주문·체결·미체결과 결제 예정 내역 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    accounts::validation::{validate_field, validate_number},
    symbols::validate_stock_code,
};

/// [`ka10075`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10075) 미체결 주문 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10075Request {
    /// 최대 1바이트 · 허용값: `0`, `1`
    pub all_stk_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub trde_tp: String,

    /// 종목코드 6자리
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub stex_tp: String,
}

impl Ka10075Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 전체 종목·거래·거래소 구분 코드가 허용 목록에 없거나
    /// 지정한 종목코드가 공백뿐이거나 6자가 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        validate_field(&self.all_stk_tp, true, 1, "", &["0", "1"])?;
        validate_field(&self.trde_tp, true, 1, "", &["0", "1", "2"])?;
        if let Some(value) = &self.stk_cd {
            validate_stock_code(value)?;
        }
        validate_field(&self.stex_tp, true, 1, "", &["0", "1", "2"])?;
        Ok(())
    }
}

/// [`ka10075`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10075) 미체결 주문 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10075Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oso: Option<Vec<Ka10075Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10075`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10075) 미체결 주문 조회 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10075Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mang_empno: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tsk_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_stt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oso_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_tot_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sel_bid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_bid: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_cntr_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unit_cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ind_invsr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp_txt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sor_yn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_pric: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10076`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10076) 체결 내역 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10076Request {
    /// 종목코드 6자리
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`
    pub qry_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub sell_tp: String,

    /// 최대 10바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub stex_tp: String,
}

impl Ka10076Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 조회·매도·거래소 구분 코드가 허용 목록에 없거나 주문번호가 10바이트를 넘으면 거부
    /// - 지정한 종목코드가 공백뿐이거나 6자가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.stk_cd {
            validate_stock_code(value)?;
        }
        validate_field(&self.qry_tp, true, 1, "", &["0", "1"])?;
        validate_field(&self.sell_tp, true, 1, "", &["0", "1", "2"])?;
        if let Some(value) = &self.ord_no {
            validate_field(value, false, 10, "", &[])?;
        }
        validate_field(&self.stex_tp, true, 1, "", &["0", "1", "2"])?;
        Ok(())
    }
}

/// [`ka10076`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10076) 체결 내역 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10076Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr: Option<Vec<Ka10076Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10076`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10076) 체결 내역 조회 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10076Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oso_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_stt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_tm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp_txt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sor_yn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_pric: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10088`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10088) 미체결 분할 주문 상세 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10088Request {
    /// 주문번호 설명은 7자리이나 길이 열에 따라 최대 20바이트로 검사
    pub ord_no: String,
}

impl Ka10088Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 주문번호가 비었거나 공백뿐이거나 20바이트를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        validate_field(&self.ord_no, true, 20, "", &[])?;
        Ok(())
    }
}

/// [`ka10088`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10088) 미체결 분할 주문 상세 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10088Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub osop: Option<Vec<Ka10088Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10088`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10088) 미체결 분할 주문 상세 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10088Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub osop_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_stt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp_txt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00007`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00007) 계좌별 주문·체결 상세 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00007Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_dt: Option<String>,

    /// 최대 1바이트 · 허용값: `1`, `2`, `3`, `4`
    pub qry_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub stk_bond_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub sell_tp: String,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 7바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_ord_no: Option<String>,

    /// 최대 6바이트 · 허용값: `%`, `KRX`, `NXT`, `SOR`
    pub dmst_stex_tp: String,
}

impl Kt00007Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 비어 있지 않은 주문일이 유효한 `YYYYMMDD` 날짜가 아니거나 요청의 구분 코드가 허용 목록에
    ///   없으면 거부
    /// - 종목코드가 12바이트, 시작 주문번호가 7바이트를 넘는 경우에도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.ord_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        validate_field(&self.qry_tp, true, 1, "", &["1", "2", "3", "4"])?;
        validate_field(&self.stk_bond_tp, true, 1, "", &["0", "1", "2"])?;
        validate_field(&self.sell_tp, true, 1, "", &["0", "1", "2"])?;
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        if let Some(value) = &self.fr_ord_no {
            validate_field(value, false, 7, "", &[])?;
        }
        validate_field(&self.dmst_stex_tp, true, 6, "", &["%", "KRX", "NXT", "SOR"])?;
        Ok(())
    }
}

/// [`kt00007`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00007) 계좌별 주문·체결 상세 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00007Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_ord_cntr_prps_dtl: Option<Vec<Kt00007Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00007`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00007) 계좌별 주문·체결 상세 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00007Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cnfm_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acpt_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsrv_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_tm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ori_ord: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_remnq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comm_ord_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_cncl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cnfm_tm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dmst_stex_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cond_uv: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00008`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00008) 계좌별 다음 날 결제 예정 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00008Request {
    /// 시작 결제번호 7자리 숫자
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strt_dcd_seq: Option<String>,
}

impl Kt00008Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 지정한 `strt_dcd_seq`가 ASCII 숫자 7자리가 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.strt_dcd_seq {
            validate_number(value, 7)?;
        }
        Ok(())
    }
}

/// [`kt00008`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00008) 계좌별 다음 날 결제 예정 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00008Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setl_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt_sum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt_sum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_nxdy_setl_frcs_prps_array: Option<Vec<Kt00008Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00008`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00008) 계좌별 다음 날 결제 예정 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00008Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engg_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub incm_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rstx: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub unp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resi_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_tp: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00009`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00009) 계좌별 주문·체결 현황 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00009Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_dt: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub stk_bond_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`, `3`, `4`
    pub mrkt_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub sell_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`
    pub qry_tp: String,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 7바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_ord_no: Option<String>,

    /// 최대 6바이트 · 허용값: `%`, `KRX`, `NXT`, `SOR`
    pub dmst_stex_tp: String,
}

impl Kt00009Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 비어 있지 않은 주문일이 유효한 `YYYYMMDD` 날짜가 아니거나 요청의 구분 코드가 허용 목록에
    ///   없으면 거부
    /// - 종목코드가 12바이트, 시작 주문번호가 7바이트를 넘는 경우에도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.ord_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        validate_field(&self.stk_bond_tp, true, 1, "", &["0", "1", "2"])?;
        validate_field(&self.mrkt_tp, true, 1, "", &["0", "1", "2", "3", "4"])?;
        validate_field(&self.sell_tp, true, 1, "", &["0", "1", "2"])?;
        validate_field(&self.qry_tp, true, 1, "", &["0", "1"])?;
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        if let Some(value) = &self.fr_ord_no {
            validate_field(value, false, 7, "", &[])?;
        }
        validate_field(&self.dmst_stex_tp, true, 6, "", &["%", "KRX", "NXT", "SOR"])?;
        Ok(())
    }
}

/// [`kt00009`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00009) 계좌별 주문·체결 현황 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00009Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_grntl_engg_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_engg_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engg_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_ord_cntr_prst_array: Option<Vec<Kt00009Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt00009`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00009) 계좌별 주문·체결 현황 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00009Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_bond_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cnfm_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsrv_oppo: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acpt_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub setl_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_deal_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comm_ord_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_cncl_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_tm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dmst_stex_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cond_uv: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
