//! 미국주식 주문 가능 금액 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{OrderValue, code, number, text};
use crate::ClientError;

request!(
    /// [`ust31490`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust31490) 미국 주식 종목·증거금률별 주문 가능 수량 요청
    Ust31490Request {
        stk_cd: 12,
        uv: 12;
        stex_tp: 2
    }
    /// - 단가가 양수가 아니거나 비어 있지 않은 거래소 코드가 NA·ND·NY 이외의 값이면 거부
    /// - 단가에 ASCII 숫자와 소수점 이외의 문자가 있거나 `Decimal`로 읽을 수 없으면 거부
    validate |r: &Ust31490Request| {
        number(&r.uv, OrderValue::Positive)?;
        if let Some(v) = &r.stex_tp
            && !v.is_empty()
        {
            code(v, &["NA", "ND", "NY"])?;
        }
        Ok(())
    }
);

response!(
    /// [`ust31490`](https://openapi.kiwoom.com/guide/apiGuideContents/38/ust31490) 미국 주식 종목·증거금률별 주문 가능 수량 응답
    Ust31490Response {
        stk_profa_rt,
        profa_rt,
        aplc_rt,
        krw_ord_rqst_yn,
        krw_ord_alowa_50,
        krw_ord_alowq_50,
        ord_alowa_50,
        ord_alowq_50,
        pred_rebuy_alowa_50,
        tdy_rebuy_alowa_50,
        krw_ord_alowa_100,
        krw_ord_alowq_100,
        ord_alowa_100,
        ord_alowq_100,
        pred_rebuy_alowa_100,
        tdy_rebuy_alowa_100,
        min_krw_ord_alowa,
        min_krw_ord_alowq,
        min_ord_alowa,
        min_ord_alowq,
        min_pred_rebuy_alowa,
        min_tdy_rebuy_alowa,
        krw_entra,
        fc_entra,
        fc_uncl_amt,
        ord_alowa,
        krw_ord_set_amt,
        krw_ord_evlt_amt,
        crnc_code
    }
);
