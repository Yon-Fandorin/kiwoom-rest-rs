//! 미국주식 주문·체결·미체결 내역 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    accounts::validation::{validate_field, validate_number, validate_range},
};

/// [`ust21050`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21050) 미국 주식 원장 미체결 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21050Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_dt: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp: Option<String>,

    /// 최대 2바이트 · 허용값: `ND`, `NY`, `NA`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Ust21050Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 비어 있지 않은 주문일이 유효한 `YYYYMMDD` 날짜가 아니거나 종목코드가 12바이트를 넘으면
    ///   거부
    /// - 지정한 매매 구분이 0·1·2, 거래소가 ND·NY·NA 이외의 값이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.ord_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        if let Some(value) = &self.slby_tp {
            validate_field(value, false, 1, "", &["0", "1", "2"])?;
        }
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 2, "", &["ND", "NY", "NA"])?;
        }
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        Ok(())
    }
}

/// [`ust21050`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21050) 미국 주식 원장 미체결 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21050Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21050Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21050`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21050) 미국 주식 원장 미체결 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21050Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_cntr_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_trde_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cncl_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_remnq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_resp_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_stat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsrv_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21150`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21150) 미국 주식 일별 주문·체결 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21150Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_dt: Option<String>,

    /// 최대 1바이트 · 허용값: `1`, `2`, `3`, `4`, `5`, `6`
    pub query_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub slby_tp: String,

    /// 최대 2바이트 · 허용값: `ND`, `NY`, `NA`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 1바이트 · 허용값: `%`, `0`, `1`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oppo_trde_tp: Option<String>,

    /// 주문번호 9자리 숫자
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_ord_no: Option<String>,
}

impl Ust21150Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 비어 있지 않은 주문일이 유효한 `YYYYMMDD` 날짜가 아니거나 조회·매매·거래소·반대매매 코드가
    ///   허용 목록에 없으면 거부
    /// - 종목코드가 12바이트를 넘거나 지정한 시작 주문번호가 ASCII 숫자 9자리가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.ord_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        validate_field(&self.query_tp, true, 1, "", &["1", "2", "3", "4", "5", "6"])?;
        validate_field(&self.slby_tp, true, 1, "", &["0", "1", "2"])?;
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 2, "", &["ND", "NY", "NA"])?;
        }
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        if let Some(value) = &self.oppo_trde_tp {
            validate_field(value, false, 1, "", &["%", "0", "1"])?;
        }
        if let Some(value) = &self.fr_ord_no {
            validate_number(value, 9)?;
        }
        Ok(())
    }
}

/// [`ust21150`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21150) 미국 주식 일별 주문·체결 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21150Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21150Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21150`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21150) 미국 주식 일별 주문·체결 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21150Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub isin_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cncl_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_msg_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsrv_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oppo_trde_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comm_ord_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_remnq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_stat_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text1: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inpt_chnl_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_resp_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_time: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21180`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21180) 미국 주식 기간별 주문 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21180Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub strt_dt: String,

    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub end_dt: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp: Option<String>,

    /// 허용값: `ND`, `NY`, `NA`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 1바이트 · 허용값: `%`, `0`, `1`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oppo_trde_tp: Option<String>,
}

impl Ust21180Request {
    /// 문서에 명시된 필드 제약과 조회 기간의 시작·종료 순서 검사
    ///
    /// # Errors
    ///
    /// - 시작일·종료일이 유효한 `YYYYMMDD` 날짜가 아니거나 시작일이 종료일보다 늦으면 거부
    /// - 종목코드가 12바이트를 넘거나 지정한 매매·거래소·반대매매 코드가 허용 목록에 없으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        validate_field(&self.strt_dt, true, 8, "day", &[])?;
        validate_field(&self.end_dt, true, 8, "day", &[])?;
        if let Some(value) = &self.slby_tp {
            validate_field(value, false, 1, "", &["0", "1", "2"])?;
        }
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 0, "", &["ND", "NY", "NA"])?;
        }
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        if let Some(value) = &self.oppo_trde_tp {
            validate_field(value, false, 1, "", &["%", "0", "1"])?;
        }
        validate_range(Some(self.strt_dt.as_str()), Some(self.end_dt.as_str()))?;
        Ok(())
    }
}

/// [`ust21180`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21180) 미국 주식 기간별 주문 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21180Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21180Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21180`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21180) 미국 주식 기간별 주문 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21180Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cncl_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsrv_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub oppo_trde_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inpt_chnl_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_remnq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comm_ord_tp_nm: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21510`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21510) 미국 주식 당일 주문·체결 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21510Request {
    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp: Option<String>,

    /// 거래소 코드 목록이 없어 다른 API의 코드를 적용하지 않고 최대 2바이트만 검사
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Ust21510Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 지정한 `slby_tp`가 0·1·2 이외의 값이거나 `stex_tp`가 2바이트, 종목코드가 12바이트를 넘으면
    /// 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.slby_tp {
            validate_field(value, false, 1, "", &["0", "1", "2"])?;
        }
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 2, "", &[])?;
        }
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        Ok(())
    }
}

/// [`ust21510`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21510) 미국 주식 당일 주문·체결 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21510Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21510Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21510`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21510) 미국 주식 당일 주문·체결 조회 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21510Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_trde_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub frgn_trde_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_pric: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cnfm_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_remnq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_resp_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_stat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsrv_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_time: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21620`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21620) 미국 주식 당일 매매 정리 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21620Request {
    /// 최대 2바이트 · 허용값: `NA`, `ND`, `NY`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 최대 12바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 1바이트 · 허용값: `0`, `1`
    pub fc_krw_tp: String,
}

impl Ust21620Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// 지정한 거래소가 ND·NY·NA 이외의 값이거나 종목코드가 12바이트를 넘거나 `fc_krw_tp`가 0·1
    /// 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.stex_tp {
            validate_field(value, false, 2, "", &["NA", "ND", "NY"])?;
        }
        if let Some(value) = &self.stk_cd {
            validate_field(value, false, 12, "", &[])?;
        }
        validate_field(&self.fc_krw_tp, true, 1, "", &["0", "1"])?;
        Ok(())
    }
}

/// [`ust21620`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21620) 미국 주식 당일 매매 정리 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21620Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<Ust21620Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`ust21620`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21620) 미국 주식 당일 매매 정리 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21620Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stex_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub slby_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crnc_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub engg_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub altx: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exch_rate: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub natn_nm: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
