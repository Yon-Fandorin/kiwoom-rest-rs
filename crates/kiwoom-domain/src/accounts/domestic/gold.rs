//! 금현물 계좌의 잔고, 예수금과 주문·거래 내역 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    accounts::validation::{validate_field, validate_range},
    symbols::GOLD_SYMBOLS,
};

/// [`kt50020`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50020) 금현물 잔고 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt50020Request {}

impl Kt50020Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

/// [`kt50020`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50020) 금현물 잔고 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50020Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_entr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_est_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub net_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_book_amt2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tot_dep_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub paym_alowa: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gold_acnt_evlt_prst: Option<Vec<Kt50020Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50020`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50020) 금현물 잔고 조회 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50020Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub real_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub avg_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cur_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub est_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub est_lspft: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub est_ratio: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vlad_tax: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub book_amt2: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pl_prch_prc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub able_qty: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50021`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50021) 금현물 예수금 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt50021Request {}

impl Kt50021Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

/// [`kt50021`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50021) 금현물 예수금 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50021Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub profa_ch: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub chck_ina_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loan: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loan_dlfe: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etc_loan_tot: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prsm_entra: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_buy_exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dly_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prsm_pymn_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pymn_alow_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_alow_amt: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50030`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50030) 금현물 주문·체결 전체 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt50030Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub ord_dt: String,

    /// 최대 1바이트 · 허용값: `1`, `2`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qry_tp: Option<String>,

    /// 최대 1바이트 · 허용값: `5`
    pub mrkt_deal_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub stk_bond_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub slby_tp: String,

    /// 금현물 종목코드 M04020000 또는 M04020100, 전체 조회는 빈 문자열
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 7바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_ord_no: Option<String>,

    /// 생략하거나 `KRX`만 지정 가능
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dmst_stex_tp: Option<String>,
}

impl Kt50030Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 주문일이 유효한 `YYYYMMDD` 날짜가 아니거나 구분 코드가 허용 목록에 없으면 거부
    /// - 비어 있지 않은 종목코드가 `M04020000`·`M04020100` 이외의 값이거나 시작 주문번호가
    ///   7바이트를 넘거나 지정한 거래소가 KRX가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.ord_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        if let Some(value) = &self.qry_tp {
            validate_field(value, false, 1, "", &["1", "2"])?;
        }
        let value = self.mrkt_deal_tp.as_str();
        validate_field(value, true, 1, "", &["5"])?;
        let value = self.stk_bond_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1", "2"])?;
        let value = self.slby_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1", "2"])?;
        if let Some(value) = &self.stk_cd
            && !value.is_empty()
        {
            validate_field(value, false, 12, "", GOLD_SYMBOLS)?;
        }
        if let Some(value) = &self.fr_ord_no {
            validate_field(value, false, 7, "", &[])?;
        }
        if let Some(value) = &self.dmst_stex_tp {
            validate_field(value, false, 6, "", &["KRX"])?;
        }
        Ok(())
    }
}

/// [`kt50030`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50030) 금현물 주문·체결 전체 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50030Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_ord_cntr_prst: Option<Vec<Kt50030Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50030`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50030) 금현물 주문·체결 전체 조회 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50030Row {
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
    pub data_send_end_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mrkt_deal_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsrv_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dcd_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_deal_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_remnq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comm_ord_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_cncl_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dmst_stex_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cond_uv: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50031`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50031) 금현물 주문·체결 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt50031Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_dt: Option<String>,

    /// 최대 1바이트 · 허용값: `1`, `2`, `3`, `4`
    pub qry_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub stk_bond_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub sell_tp: String,

    /// 금현물 종목코드 M04020000 또는 M04020100, 전체 조회는 빈 문자열
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 7바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_ord_no: Option<String>,

    /// 최대 6바이트 · 허용값: `%`, `KRX`, `NXT`, `SOR`
    pub dmst_stex_tp: String,
}

impl Kt50031Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 비어 있지 않은 주문일이 유효한 `YYYYMMDD` 날짜가 아니거나 구분 코드가 허용 목록에 없으면
    ///   거부
    /// - 비어 있지 않은 종목코드가 `M04020000`·`M04020100` 이외의 값이거나 시작 주문번호가
    ///   7바이트를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.ord_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        let value = self.qry_tp.as_str();
        validate_field(value, true, 1, "", &["1", "2", "3", "4"])?;
        let value = self.stk_bond_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1", "2"])?;
        let value = self.sell_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1", "2"])?;
        if let Some(value) = &self.stk_cd
            && !value.is_empty()
        {
            validate_field(value, false, 12, "", GOLD_SYMBOLS)?;
        }
        if let Some(value) = &self.fr_ord_no {
            validate_field(value, false, 7, "", &[])?;
        }
        let value = self.dmst_stex_tp.as_str();
        validate_field(value, true, 6, "", &["%", "KRX", "NXT", "SOR"])?;
        Ok(())
    }
}

/// [`kt50031`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50031) 금현물 주문·체결 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50031Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_ord_cntr_prps_dtl: Option<Vec<Kt50031Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50031`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50031) 금현물 주문·체결 조회 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50031Row {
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

/// [`kt50032`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50032) 금현물 거래 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt50032Request {
    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub strt_dt: Option<String>,

    /// 최대 8바이트 · 비어 있지 않으면 `YYYYMMDD` 형식의 유효한 날짜
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub end_dt: Option<String>,

    /// 1바이트 거래 구분으로 `0`부터 `7`까지 허용
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tp: Option<String>,

    /// 금현물 종목코드 M04020000 또는 M04020100, 전체 조회는 빈 문자열
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Kt50032Request {
    /// 문서에 명시된 필드 제약 검사
    /// 시작일과 종료일이 모두 있고 비어 있지 않을 때만 조회 기간 순서 검사
    ///
    /// # Errors
    ///
    /// - 비어 있지 않은 날짜가 유효한 `YYYYMMDD` 형식이 아니거나 시작일이 종료일보다 늦으면 거부
    /// - 지정한 `tp`가 0~7 이외의 코드이거나 비어 있지 않은 종목코드가 `M04020000`·`M04020100`
    ///   이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(value) = &self.strt_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        if let Some(value) = &self.end_dt {
            validate_field(value, false, 8, "day", &[])?;
        }
        if let Some(value) = &self.tp {
            validate_field(
                value,
                false,
                1,
                "",
                &["0", "1", "2", "3", "4", "5", "6", "7"],
            )?;
        }
        if let Some(value) = &self.stk_cd
            && !value.is_empty()
        {
            validate_field(value, false, 12, "", GOLD_SYMBOLS)?;
        }
        validate_range(self.strt_dt.as_deref(), self.end_dt.as_deref())?;
        Ok(())
    }
}

/// [`kt50032`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50032) 금현물 거래 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50032Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_print: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gold_trde_hist: Option<Vec<Kt50032Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50032`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50032) 금현물 거래 내역 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50032Row {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deal_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deal_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rmrk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deal_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub gold_spot_vat: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub exct_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dly_sum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub entra_remn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdia_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_deal_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uv_exrt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cmsn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uncl_ocr: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rpym_sum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spot_remn: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proc_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rcpy_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub deal_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tax_tot_amt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_dt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub proc_brch_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prcsr: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50075`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50075) 금현물 미체결 주문 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt50075Request {
    /// 최대 8바이트 · `YYYYMMDD` 형식의 유효한 날짜
    pub ord_dt: String,

    /// 최대 1바이트 · 허용값: `1`, `2`
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub qry_tp: Option<String>,

    /// 최대 1바이트 · 허용값: `5`
    pub mrkt_deal_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub stk_bond_tp: String,

    /// 최대 1바이트 · 허용값: `0`, `1`, `2`
    pub sell_tp: String,

    /// 금현물 종목코드 M04020000 또는 M04020100, 전체 조회는 빈 문자열
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 최대 7바이트
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub fr_ord_no: Option<String>,

    /// 생략하거나 `KRX`만 지정 가능
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dmst_stex_tp: Option<String>,
}

impl Kt50075Request {
    /// 문서에 명시된 요청 필드 제약 검사
    ///
    /// # Errors
    ///
    /// - 주문일이 유효한 `YYYYMMDD` 날짜가 아니거나 구분 코드가 허용 목록에 없으면 거부
    /// - 비어 있지 않은 종목코드가 `M04020000`·`M04020100` 이외의 값이거나 시작 주문번호가
    ///   7바이트를 넘거나 지정한 거래소가 KRX가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        let value = self.ord_dt.as_str();
        validate_field(value, true, 8, "day", &[])?;
        if let Some(value) = &self.qry_tp {
            validate_field(value, false, 1, "", &["1", "2"])?;
        }
        let value = self.mrkt_deal_tp.as_str();
        validate_field(value, true, 1, "", &["5"])?;
        let value = self.stk_bond_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1", "2"])?;
        let value = self.sell_tp.as_str();
        validate_field(value, true, 1, "", &["0", "1", "2"])?;
        if let Some(value) = &self.stk_cd
            && !value.is_empty()
        {
            validate_field(value, false, 12, "", GOLD_SYMBOLS)?;
        }
        if let Some(value) = &self.fr_ord_no {
            validate_field(value, false, 7, "", &[])?;
        }
        if let Some(value) = &self.dmst_stex_tp {
            validate_field(value, false, 6, "", &["KRX"])?;
        }
        Ok(())
    }
}

/// [`kt50075`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50075) 금현물 미체결 주문 조회 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50075Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_ord_oso_prst: Option<Vec<Kt50075Row>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`kt50075`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt50075) 금현물 미체결 주문 조회 응답 행
///
/// 알 수 없는 필드는 `extra`에 보존
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt50075Row {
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
    pub data_send_end_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mrkt_deal_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rsrv_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub orig_ord_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stk_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dcd_tp_nm: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub crd_deal_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_qty: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cntr_uv: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ord_remnq: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub comm_ord_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mdfy_cncl_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dmst_stex_tp: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cond_uv: Option<String>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
