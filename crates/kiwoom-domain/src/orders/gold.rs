//! 금현물 주문·정정·취소 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{OrderValue, code, number, optional_number, order_number, text};
use crate::{ClientError, symbols::GOLD_SYMBOLS};

request!(
    /// [`kt50000`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt50000) 금현물 매수 주문 요청
    Kt50000Request {
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2;
        ord_uv: 12
    }
    /// - 금현물 종목·거래 코드가 허용 목록에 없거나 수량이 양의 정수가 아니거나 비어 있지 않은 주문 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt50000Request| {
        code(&r.stk_cd, GOLD_SYMBOLS)?;
        code(&r.trde_tp, &["00", "10", "20"])?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        optional_number(&r.ord_uv)
    }
);

response!(
    /// 금현물 매수·매도 주문 응답
    ///
    /// * [`kt50000`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt50000) 금현물 매수
    ///   주문
    /// * [`kt50001`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt50001) 금현물 매도
    ///   주문
    GoldOrderResponse { ord_no }
);

request!(
    /// [`kt50001`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt50001) 금현물 매도 주문 요청
    Kt50001Request {
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2;
        ord_uv: 12
    }
    /// - 금현물 종목·거래 코드가 허용 목록에 없거나 수량이 양의 정수가 아니거나 비어 있지 않은 주문 단가가 양수가 아니면 거부
    /// - 수량과 비어 있지 않은 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt50001Request| {
        code(&r.stk_cd, GOLD_SYMBOLS)?;
        code(&r.trde_tp, &["00", "10", "20"])?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        optional_number(&r.ord_uv)
    }
);

request!(
    /// [`kt50002`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt50002) 금현물 주문 정정 요청
    Kt50002Request {
        stk_cd: 12,
        orig_ord_no: 7,
        mdfy_qty: 12,
        mdfy_uv: 12;
    }
    /// - 금현물 코드가 잘못됐거나 원주문번호가 ASCII 숫자 7자리가 아니면 거부
    /// - 수량·단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 정정 수량이 0 이상의 정수가 아니거나 정정 단가가 양수가 아니면 거부
    validate |r: &Kt50002Request| {
        code(&r.stk_cd, GOLD_SYMBOLS)?;
        order_number(&r.orig_ord_no, 7)?;
        number(&r.mdfy_qty, OrderValue::NonnegativeWhole)?;
        number(&r.mdfy_uv, OrderValue::Positive)
    }
);

response!(
    /// [`kt50002`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt50002) 금현물 주문 정정 응답
    GoldModifyResponse {
        ord_no,
        base_orig_ord_no,
        mdfy_qty
    }
);

request!(
    /// [`kt50003`](https://openapi.kiwoom.com/guide/apiGuideContents/13/kt50003) 금현물 주문 취소 요청
    Kt50003Request {
        orig_ord_no: 7,
        stk_cd: 12,
        cncl_qty: 12;
    }
    /// - 금현물 코드가 잘못됐거나 원주문번호가 ASCII 숫자 7자리가 아니거나 취소 수량이 0 이상의 정수가 아니면 거부
    /// - 취소 수량에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Kt50003Request| {
        code(&r.stk_cd, GOLD_SYMBOLS)?;
        order_number(&r.orig_ord_no, 7)?;
        number(&r.cncl_qty, OrderValue::NonnegativeWhole)
    }
);
