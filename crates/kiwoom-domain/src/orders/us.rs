//! 미국주식 일반 주문·정정·취소 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{
    OrderValue, US_BUY_TYPES, US_SELL_TYPES, code, number, optional_number, text,
};
use crate::ClientError;

fn us_price(
    tp: &str,
    price: &Option<String>,
    stop: Option<&Option<String>>,
) -> Result<(), ClientError> {
    optional_number(price)?;
    if ["00", "26", "27", "30", "34"].contains(&tp) && price.as_deref().is_none_or(str::is_empty) {
        return Err(ClientError::InvalidRequest(
            "documented limit type requires price",
        ));
    }
    if ["03", "33", "35", "36", "37"].contains(&tp)
        && price.as_deref().is_some_and(|s| !s.is_empty())
    {
        return Err(ClientError::InvalidRequest(
            "market type requires empty price",
        ));
    }
    if let Some(s) = stop {
        optional_number(s)?;
        if ["34", "35"].contains(&tp) && s.as_deref().is_none_or(str::is_empty) {
            return Err(ClientError::InvalidRequest("STOP type requires stop price"));
        }
    }
    Ok(())
}

request!(
    /// [`ust20000`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust20000) 미국 주식 매수 주문 요청
    Ust20000Request {
        stex_tp: 2,
        stk_cd: 12,
        ord_qty: 12,
        trde_tp: 2;
        ord_uv: 12
    }
    /// - 거래소·거래 코드가 잘못됐거나 수량이 양의 정수가 아니거나 주문 유형별 단가 입력 조건을 어기면 거부
    /// - 수량과 비어 있지 않은 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Ust20000Request| {
        code(&r.stex_tp, &["NA", "ND", "NY"])?;
        code(&r.trde_tp, US_BUY_TYPES)?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        us_price(&r.trde_tp, &r.ord_uv, None)
    }
);

response!(
    /// [`ust20000`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust20000) 미국 주식 매수 주문 응답
    UsBuyResponse {
        stk_nm,
        ord_no,
        fc_entra,
        tdy_rebuy_useda,
        pred_rebuy_useda,
        trst_prof_ch
    }
);

request!(
    /// [`ust20001`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust20001) 미국 주식 매도 주문 요청
    Ust20001Request {
        stk_cd: 12,
        stex_tp: 2,
        ord_qty: 12,
        trde_tp: 2;
        ord_uv: 12,
        stop_pric: 12
    }
    /// - 거래소·거래 코드가 잘못됐거나 수량이 양의 정수가 아니거나 주문 유형별 단가 입력 조건을 어기면 거부
    /// - 수량과 비어 있지 않은 단가·`stop_pric`에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    /// - 비어 있지 않은 `stop_pric`이 양수가 아니거나 거래 구분 34·35에 이 값이 없으면 거부
    validate |r: &Ust20001Request| {
        code(&r.stex_tp, &["NA", "ND", "NY"])?;
        code(&r.trde_tp, US_SELL_TYPES)?;
        number(&r.ord_qty, OrderValue::PositiveWhole)?;
        us_price(&r.trde_tp, &r.ord_uv, Some(&r.stop_pric))
    }
);

response!(
    /// [`ust20001`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust20001) 미국 주식 매도 주문 응답
    UsSellResponse {
        stk_nm,
        ord_no,
        poss_qty,
        tdy_resel_usedq,
        pred_resel_usedq
    }
);

request!(
    /// [`ust20002`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust20002) 미국 주식 주문 정정 요청
    /// 원주문 유형이 요청에 없어 STOP 주문의 `stop_pric` 필수 여부는 검사할 수 없음
    Ust20002Request {
        orig_ord_no: 9,
        stex_tp: 2,
        stk_cd: 12;
        mdfy_uv: 12,
        stop_pric: 12
    }
    /// - 거래소가 NA·ND·NY 이외의 값이거나 비어 있지 않은 정정 단가나 `stop_pric`이 양수가 아니면 거부
    /// - 비어 있지 않은 정정 단가·`stop_pric`에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Ust20002Request| {
        code(&r.stex_tp, &["NA", "ND", "NY"])?;
        optional_number(&r.mdfy_uv)?;
        optional_number(&r.stop_pric)
    }
);

response!(
    /// [`ust20002`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust20002) 미국 주식 주문 정정 응답
    UsModifyResponse {
        stk_nm,
        ord_no,
        fc_entra,
        tdy_rebuy_useda,
        pred_rebuy_useda,
        trst_prof_ch,
        mdfy_ord_qty
    }
);

request!(
    /// [`ust20003`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust20003) 미국 주식 주문 취소 요청
    Ust20003Request {
        orig_ord_no: 9,
        stex_tp: 2,
        stk_cd: 12;
    }
    /// 거래소가 NA·ND·NY 이외의 값이면 거부
    validate |r: &Ust20003Request| code(&r.stex_tp, &["NA", "ND", "NY"])
);

response!(
    /// [`ust20003`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust20003) 미국 주식 주문 취소 응답
    UsCancelResponse {
        stk_nm,
        ord_no,
        cncl_ord_qty
    }
);
