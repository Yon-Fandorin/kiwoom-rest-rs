//! 국내주식 예약 주문·정정·취소와 예약 내역 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{OrderValue, code, date, number, optional_number, reservation_dates, text};
use crate::{ClientError, dates::parse_date};

const EXCHANGES: &[&str] = &["KRX", "NXT"];

fn reservation(
    kind: &str,
    trade: &str,
    quantity: &str,
    price: &Option<String>,
    exchange: &str,
) -> Result<(), ClientError> {
    code(kind, &["1", "2", "3"])?;
    code(trade, &["00", "03", "05"])?;
    number(quantity, OrderValue::PositiveWhole)?;
    optional_number(price)?;
    code(exchange, EXCHANGES)
}

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03311 (확인일: 2026-12-29)
request!(
    /// [`kt03311`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03311) 국내 예약 매수 요청
    Kt03311Request {
        rsrv_ord_tp: 1, trde_tp: 2, stk_cd: 12, ord_qty: 10, dmst_stex_tp: 6;
        ord_uv: 10, strt_dt: 8, end_dt: 8
    }
    /// - 예약·거래·거래소 코드가 잘못됐거나 수량이 양의 정수가 아니거나 비어 있지 않은 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 비어 있지 않은 예약 날짜가 유효하지 않거나 시작일이 종료일보다 늦어도 거부
    /// - 예약 구분이 1이 아닌데 시작일이나 종료일이 빠지거나 비어 있으면 거부
    validate |r: &Kt03311Request| {
        reservation(&r.rsrv_ord_tp, &r.trde_tp, &r.ord_qty, &r.ord_uv, &r.dmst_stex_tp)?;
        // kt03311만 일반 예약의 기간 생략을 명시하므로 kt03312·kt03315·kt03316에는 이 조건을 적용하지 않음
        if r.rsrv_ord_tp != "1"
            && [&r.strt_dt, &r.end_dt]
                .into_iter()
                .any(|d| d.as_deref().is_none_or(str::is_empty))
        {
            return Err(ClientError::InvalidRequest("period reservation requires both dates"));
        }
        reservation_dates(&r.strt_dt, &r.end_dt)
    }
);

response!(
    /// 국내 예약 주문 접수·정정 응답
    ///
    /// * [`kt03311`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03311) 국내 예약 매수
    /// * [`kt03312`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03312) 국내 예약 매도
    /// * [`kt03315`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03315) 국내 신용·대출
    ///   예약 매수
    /// * [`kt03316`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03316) 국내 신용·대출
    ///   예약 매도
    /// * [`kt03320`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03320) 국내 예약 주문
    ///   단가 정정
    /// * [`kt03321`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03321) 국내 기간 예약
    ///   주문 종료일 정정
    DomesticReservationResponse { rgst_dt, rgst_seq }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03312 (확인일: 2026-12-29)
request!(
    /// [`kt03312`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03312) 국내 예약 매도 요청
    Kt03312Request {
        rsrv_ord_tp: 1, trde_tp: 2, stk_cd: 12, ord_qty: 10, dmst_stex_tp: 6;
        ord_uv: 10, strt_dt: 8, end_dt: 8
    }
    /// - 예약·거래·거래소 코드가 잘못됐거나 수량이 양의 정수가 아니거나 비어 있지 않은 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 비어 있지 않은 예약 날짜가 유효하지 않거나 시작일이 종료일보다 늦어도 거부
    validate |r: &Kt03312Request| {
        reservation(&r.rsrv_ord_tp, &r.trde_tp, &r.ord_qty, &r.ord_uv, &r.dmst_stex_tp)?;
        reservation_dates(&r.strt_dt, &r.end_dt)
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03313 (확인일: 2026-12-29)
request!(
    /// [`kt03313`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03313) 국내 예약 주문 취소 요청
    /// `ord_dt`는 주문 실행일, `rgst_dt`는 예약 등록일
    Kt03313Request {
        ord_dt: 8, rgst_dt: 8, rgst_seq: 7, rsrv_ord_tp: 1;

    }
    /// 주문일·등록일이 유효한 날짜가 아니거나 예약 구분이 1·2·3 이외의 값이면 거부
    validate |r: &Kt03313Request| {
        date(&r.ord_dt)?;
        date(&r.rgst_dt)?;
        code(&r.rsrv_ord_tp, &["1", "2", "3"])
    }
);

// 응답 표에 본문 필드가 없어 받은 값은 모두 extra에 보존
response!(
    /// [`kt03313`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03313) 국내 예약 주문 취소 응답
    DomesticReservationCancelResponse {}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03315 (확인일: 2026-12-29)
request!(
    /// [`kt03315`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03315) 국내 신용·대출 예약 매수 요청
    Kt03315Request {
        rsrv_ord_tp: 1, trde_tp: 2, crd_deal_tp: 2, stk_cd: 12, ord_qty: 10, dmst_stex_tp: 6;
        crd_loan_dt: 8, ord_uv: 10, strt_dt: 8, end_dt: 8
    }
    /// - 예약·거래·거래소 코드가 잘못됐거나 수량이 양의 정수가 아니거나 비어 있지 않은 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 비어 있지 않은 예약 날짜가 유효하지 않거나 시작일이 종료일보다 늦어도 거부
    /// - 신용 구분이 03·77 이외의 값이거나 대출일이 유효하지 않으면 거부
    /// - 신용 구분 03에서만 대출일 생략과 빈 문자열 허용
    validate |r: &Kt03315Request| {
        reservation(&r.rsrv_ord_tp, &r.trde_tp, &r.ord_qty, &r.ord_uv, &r.dmst_stex_tp)?;
        code(&r.crd_deal_tp, &["03", "77"])?;
        match r.crd_loan_dt.as_deref() {
            Some(loan) if !loan.is_empty() => date(loan)?,
            _ if r.crd_deal_tp == "77" => {
                return Err(ClientError::InvalidRequest("credit loan date required"));
            }
            _ => {}
        }
        reservation_dates(&r.strt_dt, &r.end_dt)
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03316 (확인일: 2026-12-29)
request!(
    /// [`kt03316`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03316) 국내 신용·대출 예약 매도 요청
    Kt03316Request {
        rsrv_ord_tp: 1, trde_tp: 2, crd_deal_tp: 2, crd_loan_dt: 8, stk_cd: 12, ord_qty: 10, dmst_stex_tp: 6;
        ord_uv: 10, strt_dt: 8, end_dt: 8
    }
    /// - 예약·거래·거래소 코드가 잘못됐거나 수량이 양의 정수가 아니거나 비어 있지 않은 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 비어 있지 않은 예약 날짜가 유효하지 않거나 시작일이 종료일보다 늦어도 거부
    /// - 신용 구분이 33·88 이외의 값이거나 대출일이 유효하지 않으면 거부
    validate |r: &Kt03316Request| {
        reservation(&r.rsrv_ord_tp, &r.trde_tp, &r.ord_qty, &r.ord_uv, &r.dmst_stex_tp)?;
        code(&r.crd_deal_tp, &["33", "88"])?;
        date(&r.crd_loan_dt)?;
        reservation_dates(&r.strt_dt, &r.end_dt)
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03320 (확인일: 2026-12-29)
request!(
    /// [`kt03320`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03320) 국내 예약 주문 단가 정정 요청
    Kt03320Request {
        rgst_dt: 8, rgst_seq: 7, trde_tp: 2, stk_cd: 12, ord_uv: 10, orig_rsrv_ord_tp: 1, dmst_stex_tp: 6;

    }
    /// - 등록일이 유효하지 않거나 거래·원예약·거래소 코드가 잘못됐거나 주문 단가가 양수가 아니면 거부
    /// - 주문 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt03320Request| {
        date(&r.rgst_dt)?;
        code(&r.trde_tp, &["00", "05"])?;
        number(&r.ord_uv, OrderValue::Positive)?;
        code(&r.orig_rsrv_ord_tp, &["1", "2", "3"])?;
        code(&r.dmst_stex_tp, EXCHANGES)
    }
);

macro_rules! reservation_limit {
    ($days:literal) => {
        const MAX_RESERVATION_DAYS: i64 = $days;
        const RESERVATION_TOO_LONG: &str =
            concat!("reservation range exceeds ", stringify!($days), " days");
    };
}

reservation_limit!(30);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03321 (확인일: 2026-12-29)
request!(
    /// [`kt03321`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03321) 국내 기간 예약 주문 종료일 정정 요청
    /// 원예약의 시작일은 요청만으로 확인할 수 없으므로 호출자가 기존 `strt_dt`를 그대로 지정
    Kt03321Request {
        rgst_dt: 8, rgst_seq: 7, trde_tp: 2, stk_cd: 12, strt_dt: 8, end_dt: 8, orig_rsrv_ord_tp: 1, dmst_stex_tp: 6;

    }
    /// 등록일·시작일·종료일이 유효하지 않거나 시작일이 종료일보다 늦거나 날짜 차이가 30일을 넘거나 거래·원예약·거래소 코드가 잘못되면 거부
    validate |r: &Kt03321Request| {
        date(&r.rgst_dt)?;
        code(&r.trde_tp, &["00"])?;
        let start = parse_date(&r.strt_dt)?;
        let end = parse_date(&r.end_dt)?;
        if start > end {
            return Err(ClientError::InvalidRequest("reservation range reversed"));
        }
        // 가이드에 시작일 포함 여부가 없어 시작일과 종료일의 차이로 계산
        if (end - start).num_days() > MAX_RESERVATION_DAYS {
            return Err(ClientError::InvalidRequest(RESERVATION_TOO_LONG));
        }
        code(&r.orig_rsrv_ord_tp, &["2", "3"])?;
        code(&r.dmst_stex_tp, EXCHANGES)
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03317 (확인일: 2026-12-29)
request!(
    /// [`kt03317`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03317) 일자별 국내 예약 주문 조회 요청
    Kt03317Request {
        ord_dt: 8, rsrv_ord_tp: 1, dmst_stex_tp: 6;

    }
    /// 주문일이 유효하지 않거나 예약 구분이 0~3 이외의 코드이거나 거래소가 KRX·NXT 이외의 값이면 거부
    validate |r: &Kt03317Request| {
        date(&r.ord_dt)?;
        code(&r.rsrv_ord_tp, &["0", "1", "2", "3"])?;
        code(&r.dmst_stex_tp, EXCHANGES)
    }
);

response!(
    /// [`kt03317`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03317) 일자별 국내 예약 주문 조회 응답 행
    DomesticReservationDayRow {
        rsrv_rgst_dt,
        ord_dt,
        stk_cd,
        rgst_seq,
        rsrv_ord_tp,
        stk_nm,
        ord_no,
        slby_tp,
        trde_tp,
        orig_ord_qty,
        accm_cntr_qty,
        ord_qty,
        ord_uv,
        strt_dt,
        end_dt,
        auto_abnd_yn,
        auto_abnd_dt,
        proc_cntn,
        crd_deal_tp,
        crd_loan_dt,
        inpt_dt,
        inpt_time,
        trde_tp_nm,
        rsrv_ord_tp_nm,
        slby_tp_nm,
        crd_deal_tp_nm,
        dmst_stex_tp_nm
    }
);

/// [`kt03317`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03317) 일자별 국내 예약 주문 조회 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt03317Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<DomesticReservationDayRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03318 (확인일: 2026-12-29)
request!(
    /// [`kt03318`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03318) 국내 예약 주문 내역 조회 요청
    Kt03318Request {
        base_dt_tp: 1, qry_tp: 1, rsrv_ord_tp: 1, dmst_stex_tp: 6;
        base_dt: 8
    }
    /// 비어 있지 않은 기준일이 유효하지 않거나 기준일·조회·예약·거래소 구분이 허용 목록에 없으면 거부
    validate |r: &Kt03318Request| {
        code(&r.base_dt_tp, &["0", "1"])?;
        code(&r.qry_tp, &["0", "1"])?;
        if let Some(d) = &r.base_dt
            && !d.is_empty()
        {
            date(d)?;
        }
        code(&r.rsrv_ord_tp, &["0", "1", "2", "3"])?;
        code(&r.dmst_stex_tp, EXCHANGES)
    }
);

response!(
    /// [`kt03318`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03318) 국내 예약 주문 내역 조회 응답 행
    DomesticReservationHistoryRow {
        rsrv_rgst_dt,
        rgst_seq,
        rsrv_ord_tp,
        slby_tp,
        trde_tp,
        crd_deal_tp,
        crd_loan_dt,
        stk_cd,
        stk_nm,
        orig_ord_qty,
        orig_ord_uv,
        strt_dt,
        end_dt,
        accm_cntr_qty,
        abnd_work_time,
        ord_qty,
        ord_uv,
        proc_cntn,
        ord_dt,
        rgst_dt,
        trde_tp_nm,
        rsrv_ord_tp_nm,
        slby_tp_nm,
        crd_deal_tp_nm,
        dmst_stex_tp
    }
);

/// [`kt03318`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt03318) 국내 예약 주문 내역 조회 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt03318Response {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<DomesticReservationHistoryRow>>,
    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
