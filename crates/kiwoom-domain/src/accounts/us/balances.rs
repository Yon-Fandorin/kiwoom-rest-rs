//! 미국주식 잔고, 예수금과 통화·국가별 자산 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ClientError, accounts::validation::validate_field};

/// [`ust21070`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21070) 미국 주식 원장 잔고 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21070Request {
    /// 최대 2바이트 · 허용값: `ND`, `NY`, `NA`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Ust21070Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 지정한 거래소가 ND·NY·NA 이외의 값이거나 종목코드가 12바이트를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 2, "", &["ND", "NY", "NA"])?;
        }
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        Ok(())
    }
}

/// [`ust21070`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21070) 미국 주식 원장 잔고 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21070Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_prch_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_book_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_evlt_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_prch_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_book_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_pl_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21070Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21070`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21070) 미국 주식 원장 잔고 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21070Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poss_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_cntr_sellq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pred_cntr_buyq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_cntr_sellq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_cntr_buyq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_book_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exch_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_book_uv_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now_pric_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_book_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_book_amt_krw: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21110`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21110) 해외 주식 예수금 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21110Request {}

impl Ust21110Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

/// [`ust21110`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21110) 해외 주식 예수금 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21110Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ch_uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21110Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21110`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21110) 해외 주식 예수금 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21110Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_pymn_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub futr_repl_profa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_booka: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_ord_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub futr_profa_booka: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_ch_uncla: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_etc_loana: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21111`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21111) 원화 대용을 포함한 원화 출금 가능 금액 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21111Request {}

impl Ust21111Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

/// [`ust21111`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21111) 원화 대용을 포함한 원화 출금 가능 금액 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21111Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rgst_abnd_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_pymn_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_repl_abnd_amt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21120`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21120) 통화별 예수금과 증권 평가액 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21120Request {
    /// 최대 1바이트 · 허용값: `0`, `1`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_incl_tp: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exrt_tp: Option<String>,
}

impl Ust21120Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 지정한 `cmsn_incl_tp`가 0·1, `exrt_tp`가 0·1·2 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.cmsn_incl_tp {
            validate_field(value, false, 1, "", &["0", "1"])?;
        }
        if let Some(value) = &self.exrt_tp {
            validate_field(value, false, 1, "", &["0", "1", "2"])?;
        }
        Ok(())
    }
}

/// [`ust21120`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21120) 통화별 예수금과 증권 평가액 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21120Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub won_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aset_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21120Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21120`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21120) 통화별 예수금과 증권 평가액 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21120Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt_wght: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21121`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21121) 해외 증권 원장 평가액 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21121Request {
    /// 최대 1바이트 · 허용값: `0`, `1`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_incl_tp: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exrt_tp: Option<String>,
}

impl Ust21121Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 지정한 `cmsn_incl_tp`가 0·1, `exrt_tp`가 0·1·2 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.cmsn_incl_tp {
            validate_field(value, false, 1, "", &["0", "1"])?;
        }
        if let Some(value) = &self.exrt_tp {
            validate_field(value, false, 1, "", &["0", "1", "2"])?;
        }
        Ok(())
    }
}

/// [`ust21121`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21121) 해외 증권 원장 평가액 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21121Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21121Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21121`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21121) 해외 증권 원장 평가액 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21121Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_profit_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt_wght: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21131`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21131) 지정일의 해외 증권 평가액 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21131Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub base_dt: String,
}

impl Ust21131Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 기준일이 유효한 `YYYYMMDD` 날짜가 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.base_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        Ok(())
    }
}

/// [`ust21131`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21131) 지정일의 해외 증권 평가액 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21131Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21131Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21131`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21131) 지정일의 해외 증권 평가액 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21131Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_profit_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt_wght: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21132`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21132) 지정일의 통화별 예수금과 증권 평가액 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21132Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub base_dt: String,
}

impl Ust21132Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 기준일이 유효한 `YYYYMMDD` 날짜가 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.base_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        Ok(())
    }
}

/// [`ust21132`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21132) 지정일의 통화별 예수금과 증권 평가액 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21132Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub won_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub aset_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21132Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21132`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21132) 지정일의 통화별 예수금과 증권 평가액 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21132Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt_wght: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21160`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21160) 미국 주식 예수금 상세 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21160Request {}

impl Ust21160Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

/// [`ust21160`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21160) 미국 주식 예수금 상세 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21160Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub won_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub won_dfr_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub won_etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_ord_set_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub usd_exch_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d0_setl_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d0_won_conv_alow_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d0_usd_fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_setl_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_won_conv_alow_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_usd_fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_usd_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_usd_buy_excta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d1_usd_sell_excta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_setl_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_won_conv_alow_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_usd_fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_usd_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_usd_buy_excta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d2_usd_sell_excta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d3_setl_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d3_won_conv_alow_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d3_usd_fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d3_usd_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d3_usd_buy_excta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d3_usd_sell_excta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d4_setl_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d4_won_conv_alow_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d4_usd_fx_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d4_usd_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d4_usd_buy_excta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d4_usd_sell_excta: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21170`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21170) 미국 주식 당일 종목별 실현손익 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21170Request {
    /// 최대 1바이트 · 허용값: `0`, `1`
    pub fc_krw_tp: String,
}

impl Ust21170Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// `fc_krw_tp`가 0이나 1이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.fc_krw_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1"])?;
        Ok(())
    }
}

/// [`ust21170`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21170) 미국 주식 당일 종목별 실현손익 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21170Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_prch_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prsm_aseta_krw: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21170Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21170`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21170) 미국 주식 당일 종목별 실현손익 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21170Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tdy_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_pl_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prch_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub poss_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_alowq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub now_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prch_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prch_exrt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_exrt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_chg_dfrn_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub krw_chg_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt_cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_amt_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
