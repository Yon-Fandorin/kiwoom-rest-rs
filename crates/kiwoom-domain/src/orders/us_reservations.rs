//! 미국주식 예약 주문과 예약 내역 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{
    OrderValue, US_BUY_TYPES, US_SELL_TYPES, code, date, number, optional_number, order_number,
    reservation_dates, text,
};
use crate::ClientError;

fn reservation(tp: &str, start: &Option<String>, end: &Option<String>) -> Result<(), ClientError> {
    code(tp, &["1", "2", "3"])?;
    reservation_dates(start, end)
}

request!(
    /// [`ust21200`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21200) 미국 주식 예약 매수 요청
    Ust21200Request {
        rsrv_ord_tp: 1,
        stex_tp: 2,
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2;
        rsrv_strt_dt: 8,
        rsrv_end_dt: 8,
        ord_uv: 12
    }
    /// - 예약·거래·거래소 코드가 잘못됐거나 수량이 양의 정수가 아니거나 비어 있지 않은 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 비어 있지 않은 예약 날짜가 유효하지 않거나 시작일이 종료일보다 늦어도 거부
    validate |r: &Ust21200Request| {
        reservation(&r.rsrv_ord_tp, &r.rsrv_strt_dt, &r.rsrv_end_dt)?;
        code(&r.stex_tp, &["ND", "NY", "NA"])?;
        code(&r.trde_tp, US_BUY_TYPES)?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        optional_number(&r.ord_uv)
    }
);

response!(
    /// 미국 주식 예약 매수·매도 응답
    ///
    /// * [`ust21200`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21200) 미국 주식
    ///   예약 매수
    /// * [`ust21201`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21201) 미국 주식
    ///   예약 매도
    ReservationResponse {
        rsrv_ord_no,
        frcs_dt
    }
);

request!(
    /// [`ust21201`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21201) 미국 주식 예약 매도 요청
    Ust21201Request {
        rsrv_ord_tp: 1,
        stex_tp: 2,
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2;
        rsrv_strt_dt: 8,
        rsrv_end_dt: 8,
        ord_uv: 12,
        stop_pric: 12
    }
    /// - 예약·거래·거래소 코드가 잘못됐거나 수량이 양의 정수가 아니거나 비어 있지 않은 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 단가·`stop_pric`에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 비어 있지 않은 예약 날짜가 유효하지 않거나 시작일이 종료일보다 늦어도 거부
    /// - 비어 있지 않은 `stop_pric`이 양수가 아니거나 거래 구분 34·35에 이 값이 없으면 거부
    validate |r: &Ust21201Request| {
        reservation(&r.rsrv_ord_tp, &r.rsrv_strt_dt, &r.rsrv_end_dt)?;
        code(&r.stex_tp, &["ND", "NY", "NA"])?;
        code(&r.trde_tp, US_SELL_TYPES)?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        optional_number(&r.ord_uv)?;
        optional_number(&r.stop_pric)?;
        if ["34", "35"].contains(&r.trde_tp.as_str())
            && r.stop_pric.as_deref().is_none_or(str::is_empty)
        {
            return Err(ClientError::InvalidRequest(
                "STOP reservation requires stop price"
            ));
        }
        Ok(())
    }
);

request!(
    /// [`ust21203`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21203) 미국 주식 예약 주문 취소 요청
    Ust21203Request {
        rsrv_dt: 8,
        rsrv_ord_no: 12,
        stex_tp: 2,
        stk_cd: 12;
    }
    /// 예약일이 유효하지 않거나 예약 주문번호가 ASCII 숫자 12자리가 아니거나 거래소가 ND·NY·NA 이외의 값이면 거부
    validate |r: &Ust21203Request| {
        date(&r.rsrv_dt)?;
        order_number(&r.rsrv_ord_no, 12)?;
        code(&r.stex_tp, &["ND", "NY", "NA"])
    }
);

response!(
    /// [`ust21203`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21203) 미국 주식 예약 주문 취소 응답
    ReservationCancelResponse { filler }
);

request!(
    /// [`ust21204`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21204) 미국 주식 일자별 예약 내역 요청
    Ust21204Request {
        rsrv_ord_tp: 1;
        ord_send_dt: 8
    }
    /// 예약 구분이 0~3 이외의 코드이거나 비어 있지 않은 주문 전송일이 유효하지 않으면 거부
    validate |r: &Ust21204Request| {
        code(&r.rsrv_ord_tp, &["0", "1", "2", "3"])?;
        if let Some(d) = &r.ord_send_dt
            && !d.is_empty()
        {
            date(d)?;
        }
        Ok(())
    }
);

response!(
    /// [`ust21204`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21204) 미국 주식 일자별 예약 내역 응답 행
    ReservationDayRow {
        rsrv_dt,
        ord_send_dt,
        stk_cd,
        rsrv_ord_no,
        rsrv_ord_tp,
        rsrv_ord_nm,
        stk_nm,
        ord_no,
        slby_tp,
        trde_tp,
        trde_nm,
        am_pm_tp,
        stex_nm,
        orig_ord_qty,
        accm_cntr_qty,
        ord_qty,
        ord_uv,
        rsrv_strt_dt,
        rsrv_end_dt,
        err_cntn
    }
);

/// [`ust21204`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21204) 미국 주식 일자별 예약 내역 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21204Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<ReservationDayRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

request!(
    /// [`ust21205`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21205) 미국 주식 예약 주문 내역 요청
    Ust21205Request {
        ;
        fr_rsrv_dt: 8,
        to_rsrv_dt: 8,
        fr_rsrv_ord_no: 12,
        rsrv_ord_tp: 1,
        rsrv_cncl_yn: 1,
        rsrv_proc_tp: 1,
        slby_tp: 1,
        stex_tp: 2,
        stk_cd: 12,
        base_dt_tp: 1
    }
    /// 조회 기간의 날짜나 순서가 잘못됐거나 지정한 시작 예약 주문번호가 ASCII 숫자 12자리가 아니거나 비어 있지 않은 구분 코드가 허용 목록에 없으면 거부
    validate |r: &Ust21205Request| {
        reservation_dates(&r.fr_rsrv_dt, &r.to_rsrv_dt)?;
        if let Some(number) = &r.fr_rsrv_ord_no {
            order_number(number, 12)?;
        }
        for (v, codes) in [
            (&r.rsrv_ord_tp, &["0", "1", "2", "3", "4"][..]),
            (&r.rsrv_cncl_yn, &["0", "Y", "N"][..]),
            (&r.rsrv_proc_tp, &["%", "0", "1"][..]),
            (&r.slby_tp, &["0", "1", "2"][..]),
            (&r.stex_tp, &["ND", "NY", "NA"][..]),
            (&r.base_dt_tp, &["0", "1"][..])
        ] {
            if let Some(v) = v
                && !v.is_empty()
            {
                code(v, codes)?;
            }
        }
        Ok(())
    }
);

response!(
    /// [`ust21205`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21205) 미국 주식 예약 주문 내역 응답 행
    ReservationHistoryRow {
        rsrv_dt,
        rsrv_ord_no,
        rsrv_strt_dt,
        slby_tp,
        ord_qty,
        orig_ord_qty,
        rsrv_cncl_yn,
        stk_cd,
        stk_nm,
        stex_nm,
        rsrv_ord_tp,
        rsrv_ord_nm,
        rsrv_end_dt,
        trde_tp,
        trde_nm,
        ord_uv,
        stop_pric,
        accm_cntr_qty,
        am_pm_tp,
        proc_tp,
        err_cntn
    }
);

/// [`ust21205`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust21205) 미국 주식 예약 주문 내역 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21205Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<ReservationHistoryRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
