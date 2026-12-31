//! 국내주식 소수점 주문·취소와 가능 종목·체결·잔고 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{OrderValue, code, date, number, text};
use crate::ClientError;

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14401 (확인일: 2026-12-29)
request!(
    /// [`kt14401`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14401) 소수점 매수 주문 요청
    Kt14401Request {
        stk_cd: 12, ord_amt: 15;

    }
    /// - 주문 금액에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 주문 금액이 양의 정수가 아니면 거부
    validate |r: &Kt14401Request| {
        number(&r.ord_amt, OrderValue::PositiveWhole)
    }
);

response!(
    /// 소수점 매수·매도 주문 응답
    ///
    /// * [`kt14401`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14401) 소수점 매수
    ///   주문
    /// * [`kt14402`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14402) 소수점 매도
    ///   주문
    FractionalOrderResponse {
        ord_rqst_no,
        ord_dt,
        ord_exct_dt,
        ord_time_tp
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14402 (확인일: 2026-12-29)
request!(
    /// [`kt14402`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14402) 소수점 매도 주문 요청
    Kt14402Request {
        stk_cd: 12, ord_qty: 12;

    }
    /// - 주문 수량에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 주문 수량이 양수가 아니면 거부
    validate |r: &Kt14402Request| {
        number(&r.ord_qty, OrderValue::Positive)
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14403 (확인일: 2026-12-29)
request!(
    /// [`kt14403`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14403) 소수점 주문 취소 요청
    Kt14403Request {
        ord_exct_dt: 8, ord_rqst_no: 9, stk_cd: 12;

    }
    /// 주문 실행일이 유효한 `YYYYMMDD` 날짜가 아니면 거부
    validate |r: &Kt14403Request| {
        date(&r.ord_exct_dt)
    }
);

response!(
    /// [`kt14403`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14403) 소수점 주문 취소 응답
    FractionalCancelResponse { filler }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/ka14640 (확인일: 2026-12-29)
// mrkt_tp는 길이 표기가 없는 필수값으로, 문서에 명시된 한 글자 코드만 허용
request!(
    /// [`ka14640`](https://openapi.kiwoom.com/guide/apiGuideContents/19/ka14640) 소수점 거래 가능 종목 목록 요청
    Ka14640Request {
        mrkt_tp: 1;

    }
    /// 시장 구분이 `%`·1·0 이외의 값이면 거부
    validate |r: &Ka14640Request| {
        code(&r.mrkt_tp, &["%", "1", "0"])
    }
);

response!(
    /// [`ka14640`](https://openapi.kiwoom.com/guide/apiGuideContents/19/ka14640) 소수점 거래 가능 종목 목록 응답 행
    FractionalStockRow {
        stk_cd,
        stk_nm,
        cur_prc,
        flu_rt,
        trde_qty,
        pred_pre_sig,
        pred_pre,
        jm_sosuyn
    }
);

/// [`ka14640`](https://openapi.kiwoom.com/guide/apiGuideContents/19/ka14640) 소수점 거래 가능 종목 목록 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka14640Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<FractionalStockRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14404 (확인일: 2026-12-29)
request!(
    /// [`kt14404`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14404) 소수점 주문 체결 배분 내역 요청
    Kt14404Request {
        fr_ord_dt: 8, to_ord_dt: 8, slby_tp: 1, cncl_yn: 1, mrkt_deal_tp: 1, cntr_yn: 1, dcpn_proc_tp: 1;
        stk_cd: 12
    }
    /// 주문일이 유효하지 않거나 시작일이 종료일보다 늦거나 매매·취소·시장·체결·처리 코드가 허용 목록에 없으면 거부
    validate |r: &Kt14404Request| {
        period(&r.fr_ord_dt, &r.to_ord_dt)?;
        code(&r.slby_tp, &["%", "1", "2"])?;
        code(&r.cncl_yn, &["%", "Y", "N"])?;
        code(&r.mrkt_deal_tp, &["%", "0", "1"])?;
        code(&r.cntr_yn, &["%", "Y"])?;
        code(&r.dcpn_proc_tp, &["%"])
    }
);

response!(
    /// [`kt14404`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14404) 소수점 주문 체결 배분 내역 응답 행
    FractionalExecutionRow {
        cntr_dt,
        ord_dt,
        ord_no,
        stk_cd,
        stk_nm,
        slby_tp,
        slby_tp_nm,
        ord_amt,
        ord_qty,
        rqst_base_pric,
        cntr_qty,
        cntr_uv,
        cntr_amt,
        cmsn,
        tax,
        cntr_time,
        ord_time,
        ord_exct_time,
        cncl_yn,
        cncl_yn_nm,
        dcpn_proc_yn,
        dcpn_proc_yn_nm,
        proc_cntn,
        ord_time_tp
    }
);

/// [`kt14404`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14404) 소수점 주문 체결 배분 내역 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt14404Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<FractionalExecutionRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14405 (확인일: 2026-12-29)
request!(
    /// [`kt14405`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14405) 소수점 미체결 내역 요청
    Kt14405Request {
        slby_tp: 1;
        stk_cd: 12
    }
    /// 매매 구분이 `%`·1·2 이외의 값이면 거부
    validate |r: &Kt14405Request| {
        code(&r.slby_tp, &["%", "1", "2"])
    }
);

response!(
    /// [`kt14405`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14405) 소수점 미체결 내역 응답 행
    FractionalOpenOrderRow {
        ord_dt,
        ord_exct_dt,
        ord_rqst_no,
        stk_cd,
        stk_nm,
        slby_tp,
        slby_tp_nm,
        ord_amt,
        ord_qty,
        ord_uv,
        proc_tp_nm,
        proc_cntn,
        dcpn_proc_tp,
        ord_time,
        ord_time_tp
    }
);

/// [`kt14405`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14405) 소수점 미체결 내역 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt14405Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<FractionalOpenOrderRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14406 (확인일: 2026-12-29)
request!(
    /// [`kt14406`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14406) 소수점 주문 가능 금액 요청
    Kt14406Request {
        slby_tp: 1, stk_cd: 12;

    }
    /// 매매 구분이 1이나 2가 아니면 거부
    validate |r: &Kt14406Request| {
        code(&r.slby_tp, &["1", "2"])
    }
);

response!(
    /// [`kt14406`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14406) 소수점 주문 가능 금액 응답
    Kt14406Response {
        buy_alowa,
        sell_alowq
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14407 (확인일: 2026-12-29)
request!(
    /// [`kt14407`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14407) 소수점 잔고 조회 요청
    Kt14407Request {
        qry_tp: 1;

    }
    /// 조회 구분이 0이나 1이 아니면 거부
    validate |r: &Kt14407Request| {
        code(&r.qry_tp, &["0", "1"])
    }
);

response!(
    /// [`kt14407`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14407) 소수점 잔고 조회 응답 행
    FractionalBalanceRow {
        stk_cd,
        stk_nm,
        real_qty,
        sell_alowq,
        qty,
        pred_sellq,
        pred_buyq,
        tdy_sellq,
        tdy_buyq,
        avg_prc,
        cur_prc,
        est_lspft,
        est_ratio,
        book_amt2,
        est_amt,
        cmsn,
        tax,
        pl_prch_prc,
        pred_net_trde_qty,
        tdy_net_trde_qty,
        cnvt_frcs_qty
    }
);

/// [`kt14407`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14407) 소수점 잔고 조회 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt14407Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_est_amt: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_book_amt2: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_lspft: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_lspft_ratio: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<FractionalBalanceRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14430 (확인일: 2026-12-29)
request!(
    /// [`kt14430`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14430) 소수점 주식의 온주 전환 내역 요청
    Kt14430Request {
        qry_fr_dt: 8, qry_to_dt: 8, stat_tp: 1;

    }
    /// 조회일이 유효하지 않거나 시작일이 종료일보다 늦거나 상태 코드가 `%`·0·1·2 이외의 값이면 거부
    validate |r: &Kt14430Request| {
        period(&r.qry_fr_dt, &r.qry_to_dt)?;
        code(&r.stat_tp, &["%", "0", "1", "2"])
    }
);

response!(
    /// [`kt14430`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14430) 소수점 주식의 온주 전환 내역 응답 행
    FractionalConversionRow {
        rqst_dt,
        rqst_time,
        seq,
        stat_tp,
        stk_cd,
        stk_nm,
        cnvt_rqst_qty,
        cnvt_dt,
        cnvt_time
    }
);

/// [`kt14430`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14430) 소수점 주식의 온주 전환 내역 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt14430Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<FractionalConversionRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14641 (확인일: 2026-12-29)
/// [`kt14641`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14641) 소수점 거래 가능 여부 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt14641Request {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Kt14641Request {
    /// 소수점 주문 가능 여부 조회 요청 검사
    ///
    /// # Errors
    ///
    /// 선택 종목코드에 별도 제약이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

response!(
    /// [`kt14641`](https://openapi.kiwoom.com/guide/apiGuideContents/19/kt14641) 소수점 거래 가능 여부 응답
    Kt14641Response { dcpn_ord_alow_yn }
);

fn period(start: &str, end: &str) -> Result<(), ClientError> {
    date(start)?;
    date(end)?;
    if start > end {
        return Err(ClientError::InvalidRequest("start date after end date"));
    }
    Ok(())
}
