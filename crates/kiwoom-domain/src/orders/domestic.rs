//! 국내주식 현금·신용 주문 계약
//! 응답을 함께 쓰는 요청은 같은 계열에 배치

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{OrderValue, code, date, number, optional_number, order_number, text};
use crate::ClientError;

const DOMESTIC_TYPES: &[&str] = &[
    "0", "3", "5", "81", "61", "6", "7", "10", "13", "16", "20", "23", "26", "28", "29", "30",
    "31", "40", "46", "47",
];

request!(
    /// [`kt10000`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt10000) 국내 주식 매수 주문 요청
    Kt10000Request {
        dmst_stex_tp: 3,
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2;
        ord_uv: 12,
        cond_uv: 12
    }
    /// - 거래소·거래 코드가 허용 목록에 없거나 수량이 양의 정수가 아니거나 비어 있지 않은 주문·조건 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 주문·조건 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt10000Request| {
        code(&r.dmst_stex_tp, &["KRX", "NXT", "SOR"])?;
        code(&r.trde_tp, DOMESTIC_TYPES)?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        optional_number(&r.ord_uv)?;
        optional_number(&r.cond_uv)
    }
);

response!(
    /// 국내 주식 현금·신용 매수·매도 주문 응답
    ///
    /// * [`kt10000`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt10000) 국내 주식 매수
    ///   주문
    /// * [`kt10001`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt10001) 국내 주식 매도
    ///   주문
    /// * [`kt10006`](https://openapi.kiwoom.com/guide/apiGuideContents/16/kt10006) 신용 매수 주문
    /// * [`kt10007`](https://openapi.kiwoom.com/guide/apiGuideContents/16/kt10007) 신용 매도 주문
    DomesticOrderResponse {
        ord_no,
        dmst_stex_tp
    }
);

request!(
    /// [`kt10001`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt10001) 국내 주식 매도 주문 요청
    Kt10001Request {
        dmst_stex_tp: 3,
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2;
        ord_uv: 12,
        cond_uv: 12
    }
    /// - 거래소·거래 코드가 허용 목록에 없거나 수량이 양의 정수가 아니거나 비어 있지 않은 주문·조건 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 주문·조건 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt10001Request| {
        code(&r.dmst_stex_tp, &["KRX", "NXT", "SOR"])?;
        code(&r.trde_tp, DOMESTIC_TYPES)?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        optional_number(&r.ord_uv)?;
        optional_number(&r.cond_uv)
    }
);

request!(
    /// [`kt10002`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt10002) 국내 주식 주문 정정 요청
    Kt10002Request {
        dmst_stex_tp: 3,
        orig_ord_no: 7,
        stk_cd: 12,
        mdfy_qty: 12,
        mdfy_uv: 12;
        mdfy_cond_uv: 12
    }
    /// - 거래소 코드가 잘못됐거나 원주문번호가 ASCII 숫자 7자리가 아니면 거부
    /// - 수량·단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 정정 수량이 0 이상의 정수가 아니거나 정정 단가가 양수가 아니면 거부
    /// - 조건 단가는 생략과 빈 문자열을 허용하며 그 외에는 양수만 허용
    validate |r: &Kt10002Request| {
        code(&r.dmst_stex_tp, &["KRX", "NXT", "SOR"])?;
        order_number(&r.orig_ord_no, 7)?;
        number(&r.mdfy_qty, OrderValue::NonnegativeWhole)?;
        number(&r.mdfy_uv, OrderValue::Positive)?;
        optional_number(&r.mdfy_cond_uv)
    }
);

response!(
    /// 국내 주식 현금·신용 주문 정정 응답
    ///
    /// * [`kt10002`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt10002) 국내 주식 주문
    ///   정정
    /// * [`kt10008`](https://openapi.kiwoom.com/guide/apiGuideContents/16/kt10008) 신용 주문 정정
    DomesticModifyResponse {
        ord_no,
        base_orig_ord_no,
        mdfy_qty,
        dmst_stex_tp
    }
);

request!(
    /// [`kt10003`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt10003) 국내 주식 주문 취소 요청
    Kt10003Request {
        dmst_stex_tp: 3,
        orig_ord_no: 7,
        stk_cd: 12,
        cncl_qty: 12;
    }
    /// - 거래소 코드가 잘못됐거나 원주문번호가 ASCII 숫자 7자리가 아니거나 취소 수량이 0 이상의 정수가 아니면 거부
    /// - 취소 수량에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt10003Request| {
        code(&r.dmst_stex_tp, &["KRX", "NXT", "SOR"])?;
        order_number(&r.orig_ord_no, 7)?;
        number(&r.cncl_qty, OrderValue::NonnegativeWhole)
    }
);

response!(
    /// 국내 주식 현금 주문과 금현물 주문 취소 응답
    ///
    /// * [`kt10003`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt10003) 국내 주식 주문
    ///   취소
    /// * [`kt50003`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt50003) 금현물 주문
    ///   취소
    CancelResponse {
        ord_no,
        base_orig_ord_no,
        cncl_qty
    }
);

request!(
    /// [`kt10006`](https://openapi.kiwoom.com/guide/apiGuideContents/16/kt10006) 신용 매수 주문 요청
    Kt10006Request {
        dmst_stex_tp: 3,
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2;
        ord_uv: 12,
        cond_uv: 12
    }
    /// - 거래소·거래 코드가 허용 목록에 없거나 수량이 양의 정수가 아니거나 비어 있지 않은 주문·조건 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 주문·조건 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt10006Request| {
        code(&r.dmst_stex_tp, &["KRX", "NXT", "SOR"])?;
        code(&r.trde_tp, DOMESTIC_TYPES)?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        optional_number(&r.ord_uv)?;
        optional_number(&r.cond_uv)
    }
);

request!(
    /// [`kt10007`](https://openapi.kiwoom.com/guide/apiGuideContents/16/kt10007) 신용 매도 주문 요청
    Kt10007Request {
        dmst_stex_tp: 3,
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2,
        crd_deal_tp: 2;
        ord_uv: 12,
        crd_loan_dt: 8,
        cond_uv: 12
    }
    /// - 거래소·거래·신용 코드가 잘못됐거나 수량이 양의 정수가 아니거나 비어 있지 않은 주문·조건 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 주문·조건 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 대출일이 유효하지 않으면 거부하되 신용 구분 99는 생략과 빈 문자열 허용
    validate |r: &Kt10007Request| {
        code(&r.dmst_stex_tp, &["KRX", "NXT", "SOR"])?;
        code(&r.trde_tp, DOMESTIC_TYPES)?;
        code(&r.crd_deal_tp, &["33", "99"])?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        optional_number(&r.ord_uv)?;
        optional_number(&r.cond_uv)?;
        if r.crd_deal_tp == "33" {
            date(
                r.crd_loan_dt
                    .as_deref()
                    .ok_or(ClientError::InvalidRequest("credit loan date required"))?
            )?;
        } else if let Some(d) = &r.crd_loan_dt
            && !d.is_empty()
        {
            date(d)?;
        }
        Ok(())
    }
);

request!(
    /// [`kt10008`](https://openapi.kiwoom.com/guide/apiGuideContents/16/kt10008) 신용 주문 정정 요청
    Kt10008Request {
        dmst_stex_tp: 3,
        orig_ord_no: 7,
        stk_cd: 12,
        mdfy_qty: 12,
        mdfy_uv: 12;
        mdfy_cond_uv: 12
    }
    /// - 거래소 코드가 잘못됐거나 원주문번호가 ASCII 숫자 7자리가 아니면 거부
    /// - 수량·단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 정정 수량이 0 이상의 정수가 아니거나 정정 단가가 양수가 아니면 거부
    /// - 조건 단가는 생략과 빈 문자열을 허용하며 그 외에는 양수만 허용
    validate |r: &Kt10008Request| {
        code(&r.dmst_stex_tp, &["KRX", "NXT", "SOR"])?;
        order_number(&r.orig_ord_no, 7)?;
        number(&r.mdfy_qty, OrderValue::NonnegativeWhole)?;
        number(&r.mdfy_uv, OrderValue::Positive)?;
        optional_number(&r.mdfy_cond_uv)
    }
);

request!(
    /// [`kt10009`](https://openapi.kiwoom.com/guide/apiGuideContents/16/kt10009) 신용 주문 취소 요청
    Kt10009Request {
        dmst_stex_tp: 3,
        orig_ord_no: 7,
        stk_cd: 12,
        cncl_qty: 12;
    }
    /// - 거래소 코드가 잘못됐거나 원주문번호가 ASCII 숫자 7자리가 아니거나 취소 수량이 0 이상의 정수가 아니면 거부
    /// - 취소 수량에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt10009Request| {
        code(&r.dmst_stex_tp, &["KRX", "NXT", "SOR"])?;
        order_number(&r.orig_ord_no, 7)?;
        number(&r.cncl_qty, OrderValue::NonnegativeWhole)
    }
);

response!(
    /// [`kt10009`](https://openapi.kiwoom.com/guide/apiGuideContents/16/kt10009) 신용 주문 취소 응답
    CreditCancelResponse {
        ord_no,
        base_orig_ord_no,
        cncl_qty
    }
);
