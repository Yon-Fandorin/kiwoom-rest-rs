//! 미국주식 실현손익과 매매 손익 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    accounts::validation::{validate_field, validate_range},
};

/// [`ust21530`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21530) 미국 주식 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21530Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strt_dt: Option<String>,

    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_dt: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_krw_tp: Option<String>,
}

impl Ust21530Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// - 비어 있지 않은 날짜가 유효한 `YYYYMMDD` 형식이 아니거나 시작일이 종료일보다 늦으면 거부
    /// - 지정한 `fc_krw_tp`가 0이나 1이 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.strt_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        if let Some(value) = &self.end_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        if let Some(value) = &self.fc_krw_tp {
            validate_field(value, false, 1, "", &["0", "1"])?;
        }
        validate_range(self.strt_dt.as_deref(), self.end_dt.as_deref())?;
        Ok(())
    }
}

/// [`ust21530`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21530) 미국 주식 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21530Response {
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
    pub tot_pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21530Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21530`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21530) 미국 주식 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21530Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_sell_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prch_exrt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_exrt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_chg_dfrn_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_chg_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comm_ord_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21610`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21610) 미국 주식 당일 매매 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21610Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_dt: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`
    pub qry_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`
    pub fc_krw_tp: String,
}

impl Ust21610Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 비어 있지 않은 기준일이 유효한 `YYYYMMDD` 날짜가 아니거나 `qry_tp` 또는 `fc_krw_tp`가 0·1
    /// 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.base_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        let value = self.qry_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1"])?;
        let value = self.fc_krw_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1"])?;
        Ok(())
    }
}

/// [`ust21610`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21610) 미국 주식 당일 매매 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21610Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_cmsn_altx: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exch_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21610Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21610`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21610) 미국 주식 당일 매매 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21610Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_avg_buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_buyq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_avg_sell_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sellq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_altx: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bf_prch_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exch_rate: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21630`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21630) 미국 주식 당일 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21630Request {
    /// 허용값: `ND`, `NY`, `NA`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`
    pub fc_krw_tp: String,
}

impl Ust21630Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 지정한 거래소가 ND·NY·NA 이외의 값이거나 종목코드가 12바이트를 넘거나 `fc_krw_tp`가 0·1
    /// 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 0, "", &["ND", "NY", "NA"])?;
        }
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        let value = self.fc_krw_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1"])?;
        Ok(())
    }
}

/// [`ust21630`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21630) 미국 주식 당일 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21630Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_tdy_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_tdy_pl_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21630Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21630`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21630) 미국 주식 당일 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21630Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_sellq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_sella: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altx: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exch_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21640`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21640) 미국 주식 일별·종목별 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21640Request {
    /// 허용값: `ND`, `NY`, `NA`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub cntr_dt: String,

    /// 최대 1바이트 · 허용값: `0`, `1`
    pub fc_krw_tp: String,
}

impl Ust21640Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 체결일이 유효한 `YYYYMMDD` 날짜가 아니거나 `fc_krw_tp`가 0·1 이외의 값이면 거부
    /// - 지정한 거래소가 ND·NY·NA 이외의 값이거나 종목코드가 12바이트를 넘어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 0, "", &["ND", "NY", "NA"])?;
        }
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        let value = self.cntr_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        let value = self.fc_krw_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1"])?;
        Ok(())
    }
}

/// [`ust21640`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21640) 미국 주식 일별·종목별 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21640Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21640Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21640`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21640) 미국 주식 일별·종목별 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21640Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_sellq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_buy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_sella: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altx: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exch_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21660`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21660) 미국 주식 일별 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21660Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strt_dt: Option<String>,

    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_dt: Option<String>,
}

impl Ust21660Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// 비어 있지 않은 날짜가 유효한 `YYYYMMDD` 형식이 아니거나 시작일이 종료일보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.strt_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        if let Some(value) = &self.end_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        validate_range(self.strt_dt.as_deref(), self.end_dt.as_deref())?;
        Ok(())
    }
}

/// [`ust21660`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21660) 미국 주식 일별 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21660Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21660Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21660`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21660) 미국 주식 일별 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21660Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21661`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21661) 미국 주식 월별 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21661Request {
    /// 최대 6바이트 · 비어 있지 않으면 `YYYYMM` 형식의 유효한 월
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strt_dt: Option<String>,

    /// 최대 6바이트 · 비어 있지 않으면 `YYYYMM` 형식의 유효한 월
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_dt: Option<String>,
}

impl Ust21661Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// 비어 있지 않은 연월이 유효한 `YYYYMM` 형식이 아니거나 시작 월이 종료 월보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.strt_dt {
            validate_field(value, false, 6, "month", &[])?;
        }
        if let Some(value) = &self.end_dt {
            validate_field(value, false, 6, "month", &[])?;
        }
        validate_range(self.strt_dt.as_deref(), self.end_dt.as_deref())?;
        Ok(())
    }
}

/// [`ust21661`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21661) 미국 주식 월별 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21661Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21661Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21661`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21661) 미국 주식 월별 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21661Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
