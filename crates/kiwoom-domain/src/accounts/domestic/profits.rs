//! 국내 실현손익과 당일 매매일지 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    accounts::validation::{validate_field, validate_range},
    symbols::validate_stock_code,
};

/// [`ka10072`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10072) 지정일의 종목별 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10072Request {
    /// 종목코드 6자리
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub strt_dt: String,
}

impl Ka10072Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `strt_dt`가 유효한 `YYYYMMDD` 날짜가 아니거나 지정한 종목코드가 공백뿐이거나 6자가 아니면
    /// 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.stk_cd {
            validate_stock_code(value)?;
        }
        let value = self.strt_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        Ok(())
    }
}

/// [`ka10072`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10072) 지정일의 종목별 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10072Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_stk_div_rlzt_pl: Option<Vec<Ka10072Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10072`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10072) 지정일의 종목별 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10072Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sel_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wthd_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd_1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sel_pl_1: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10073`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10073) 지정 기간의 일자별·종목별 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10073Request {
    /// 종목코드 6자리
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub strt_dt: String,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub end_dt: String,
}

impl Ka10073Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// - 시작일·종료일이 유효한 `YYYYMMDD` 날짜가 아니거나 시작일이 종료일보다 늦으면 거부
    /// - 지정한 종목코드가 공백뿐이거나 6자가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.stk_cd {
            validate_stock_code(value)?;
        }
        let value = self.strt_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        let value = self.end_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        validate_range(Some(self.strt_dt.as_str()), Some(self.end_dt.as_str()))?;
        Ok(())
    }
}

/// [`ka10073`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10073) 지정 기간의 일자별·종목별 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10073Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_stk_rlzt_pl: Option<Vec<Ka10073Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10073`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10073) 지정 기간의 일자별·종목별 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10073Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_htssel_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sel_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub wthd_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub loan_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_tp: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10074`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10074) 일자별 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10074Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub strt_dt: String,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub end_dt: String,
}

impl Ka10074Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// 시작일·종료일이 유효한 `YYYYMMDD` 날짜가 아니거나 시작일이 종료일보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.strt_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        let value = self.end_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        validate_range(Some(self.strt_dt.as_str()), Some(self.end_dt.as_str()))?;
        Ok(())
    }
}

/// [`ka10074`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10074) 일자별 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10074Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rlzt_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt_rlzt_pl: Option<Vec<Ka10074Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10074`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10074) 일자별 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10074Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sel_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_tax: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10077`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10077) 당일 실현손익 상세 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10077Request {
    /// 종목코드 6자리
    pub stk_cd: String,
}

impl Ka10077Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 공백뿐이거나 문자 수가 6이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        validate_stock_code(&self.stk_cd)
    }
}

/// [`ka10077`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10077) 당일 실현손익 상세 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10077Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_rlzt_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_rlzt_pl_dtl: Option<Vec<Ka10077Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10077`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10077) 당일 실현손익 상세 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10077Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sel_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10170`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10170) 당일 매매 일지 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10170Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_dt: Option<String>,

    /// 최대 1바이트 · 허용값: `1`, `2`
    pub ottks_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub ch_crd_tp: String,
}

impl Ka10170Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 비어 있지 않은 기준일이 유효한 `YYYYMMDD` 날짜가 아니거나
    /// `ottks_tp`가 1·2, `ch_crd_tp`가 0·1·2 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.base_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        let value = self.ottks_tp.as_str();
        validate_field(value, true, 1, "", &["1", "2"])?;
        let value = self.ch_crd_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1", "2"])?;
        Ok(())
    }
}

/// [`ka10170`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10170) 당일 매매 일지 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10170Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_cmsn_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_trde_diary: Option<Vec<Ka10170Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ka10170`](https://openapi.kiwoom.com/guide/apiGuideContents/08/ka10170) 당일 매매 일지 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10170Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_avg_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sel_avg_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_alm_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
