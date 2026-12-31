//! 미국주식 기간별 수익률과 기간 시작·종료 자산 비교 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    accounts::validation::{validate_field, validate_range},
};

/// [`usa21670`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21670) 미국 주식 일별 계좌 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa21670Request {
    /// `YYYYMMDD` 형식의 유효한 날짜
    pub from: String,

    /// `YYYYMMDD` 형식의 유효한 날짜
    pub to: String,
}

impl Usa21670Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// 시작일·종료일이 유효한 `YYYYMMDD` 날짜가 아니거나 시작일이 종료일보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.from.as_str();
        validate_field(value, true, 0, "day", &[])?;
        let value = self.to.as_str();
        validate_field(value, true, 0, "day", &[])?;
        validate_range(Some(self.from.as_str()), Some(self.to.as_str()))?;
        Ok(())
    }
}

/// [`usa21670`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21670) 미국 주식 일별 계좌 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21670Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Usa21670Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21670`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21670) 미국 주식 일별 계좌 수익률 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21670Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvid_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acum_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pymn_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dast: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dly_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_outq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_inq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ina_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exrt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21680`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21680) 미국 주식 월별 계좌 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa21680Request {
    /// `YYYYMM` 형식의 유효한 월
    pub from: String,

    /// `YYYYMM` 형식의 유효한 월
    pub to: String,
}

impl Usa21680Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// 시작 월·종료 월이 유효한 `YYYYMM` 형식이 아니거나 시작 월이 종료 월보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.from.as_str();
        validate_field(value, true, 0, "month", &[])?;
        let value = self.to.as_str();
        validate_field(value, true, 0, "month", &[])?;
        validate_range(Some(self.from.as_str()), Some(self.to.as_str()))?;
        Ok(())
    }
}

/// [`usa21680`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21680) 미국 주식 월별 계좌 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21680Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Usa21680Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21680`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21680) 미국 주식 월별 계좌 수익률 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21680Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvid_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acum_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pymn_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dast: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dly_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_outq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_inq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ina_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exrt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21690`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21690) 미국 주식 연도별 계좌 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa21690Request {
    /// `0000`을 제외한 네 자리 연도
    pub from: String,

    /// `0000`을 제외한 네 자리 연도
    pub to: String,
}

impl Usa21690Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// 연도가 ASCII 숫자 4자리가 아니거나 `0000`이거나 시작 연도가 종료 연도보다 크면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.from.as_str();
        validate_field(value, true, 0, "year", &[])?;
        let value = self.to.as_str();
        validate_field(value, true, 0, "year", &[])?;
        validate_range(Some(self.from.as_str()), Some(self.to.as_str()))?;
        Ok(())
    }
}

/// [`usa21690`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21690) 미국 주식 연도별 계좌 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21690Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Usa21690Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21690`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21690) 미국 주식 연도별 계좌 수익률 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21690Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvid_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acum_pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pymn_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dast: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dly_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_outq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_inq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ina_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exrt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21730`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21730) 미국 주식 일별 종목 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa21730Request {
    /// `YYYYMMDD` 형식의 유효한 날짜
    pub from: String,

    /// `YYYYMMDD` 형식의 유효한 날짜
    pub to: String,

    /// 허용값: `NA`, `ND`, `NY`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 필수 종목코드
    /// 빈 문자열과 공백뿐인 값은 거부
    pub stk_cd: String,
}

impl Usa21730Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// - 시작일·종료일이 유효한 `YYYYMMDD` 날짜가 아니거나 시작일이 종료일보다 늦으면 거부
    /// - 지정한 거래소가 ND·NY·NA 이외의 값이거나 종목코드가 비었거나 공백뿐이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.from.as_str();
        validate_field(value, true, 0, "day", &[])?;
        let value = self.to.as_str();
        validate_field(value, true, 0, "day", &[])?;
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 0, "", &["NA", "ND", "NY"])?;
        }
        let value = self.stk_cd.as_str();
        validate_field(value, true, 0, "", &[])?;
        validate_range(Some(self.from.as_str()), Some(self.to.as_str()))?;
        Ok(())
    }
}

/// [`usa21730`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21730) 미국 주식 일별 종목 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21730Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Usa21730Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21730`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21730) 미국 주식 일별 종목 수익률 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21730Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_inq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_outq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvid_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21731`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21731) 미국 주식 월별 종목 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa21731Request {
    /// `YYYYMM` 형식의 유효한 월
    pub from: String,

    /// `YYYYMM` 형식의 유효한 월
    pub to: String,

    /// 허용값: `NA`, `ND`, `NY`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 필수 종목코드
    /// 빈 문자열과 공백뿐인 값은 거부
    pub stk_cd: String,
}

impl Usa21731Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// - 시작 월·종료 월이 유효한 `YYYYMM` 형식이 아니거나 시작 월이 종료 월보다 늦으면 거부
    /// - 지정한 거래소가 ND·NY·NA 이외의 값이거나 종목코드가 비었거나 공백뿐이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.from.as_str();
        validate_field(value, true, 0, "month", &[])?;
        let value = self.to.as_str();
        validate_field(value, true, 0, "month", &[])?;
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 0, "", &["NA", "ND", "NY"])?;
        }
        let value = self.stk_cd.as_str();
        validate_field(value, true, 0, "", &[])?;
        validate_range(Some(self.from.as_str()), Some(self.to.as_str()))?;
        Ok(())
    }
}

/// [`usa21731`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21731) 미국 주식 월별 종목 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21731Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Usa21731Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21731`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21731) 미국 주식 월별 종목 수익률 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21731Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_inq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_outq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvid_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21732`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21732) 미국 주식 연도별 종목 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa21732Request {
    /// `0000`을 제외한 네 자리 연도
    pub from: String,

    /// `0000`을 제외한 네 자리 연도
    pub to: String,

    /// 허용값: `NA`, `ND`, `NY`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 필수 종목코드
    /// 빈 문자열과 공백뿐인 값은 거부
    pub stk_cd: String,
}

impl Usa21732Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// - 연도가 ASCII 숫자 4자리가 아니거나 `0000`이거나 시작 연도가 종료 연도보다 크면 거부
    /// - 지정한 거래소가 ND·NY·NA 이외의 값이거나 종목코드가 비었거나 공백뿐이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.from.as_str();
        validate_field(value, true, 0, "year", &[])?;
        let value = self.to.as_str();
        validate_field(value, true, 0, "year", &[])?;
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 0, "", &["NA", "ND", "NY"])?;
        }
        let value = self.stk_cd.as_str();
        validate_field(value, true, 0, "", &[])?;
        validate_range(Some(self.from.as_str()), Some(self.to.as_str()))?;
        Ok(())
    }
}

/// [`usa21732`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21732) 미국 주식 연도별 종목 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21732Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Usa21732Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa21732`](https://openapi.kiwoom.com/guide/apiGuideContents/32/usa21732) 미국 주식 연도별 종목 수익률 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa21732Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_base_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prft_rt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_stk_evlta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frst_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_inq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_outq_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dvid_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21650`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21650) 미국 주식 기간별 수익률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21650Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub fr_dt: String,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub to_dt: String,
}

impl Ust21650Request {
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

/// [`ust21650`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21650) 미국 주식 기간별 수익률 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21650Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_dfr_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_fc_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_fc_dfr_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_fc_etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_frgn_stk_evltv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_tot_evltv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_dfr_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_fc_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_fc_dfr_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_fc_etc_loana: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_frgn_stk_evltv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to_tot_evltv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_rcpta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fc_payma: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_rcpta: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chg_payma: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_inqa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_outqa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub invt_bsamt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub evlt_profit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profit_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub io_bsamt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tern_rt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
