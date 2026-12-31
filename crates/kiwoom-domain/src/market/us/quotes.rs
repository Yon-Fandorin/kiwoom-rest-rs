//! 미국주식 호가·체결·일별 시세 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ClientError, common::UsExchange, dates::BrokerDate, market::validation::nonempty};

us_quote_request!(
    /// [`usa20100`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20100) 미국 주식 현재가와 종목 정보 요청
    Usa20100Request
);

fields! {
    /// [`usa20100`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20100) 미국 주식 현재가와 종목 정보 응답
    /// `mac`은 천 달러 단위이며 `base_exrt`는 과거 체결 환율을 확정할 수 없는 시세 정보
    Usa20100Response {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        week52_hgst_pric => "52wk_hgst_pric",
        week52_hgst_pric_pre_rt => "52wk_hgst_pric_pre_rt",
        week52_hgst_pric_dt => "52wk_hgst_pric_dt",
        week52_lwst_pric => "52wk_lwst_pric",
        week52_lwst_pric_pre_rt => "52wk_lwst_pric_pre_rt",
        week52_lwst_pric_dt => "52wk_lwst_pric_dt",
        stk_cnt,
        mac,
        setl_mm,
        lg_inds_cd,
        sm_inds_cd,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        oyr_hgst,
        oyr_hgst_dt,
        oyr_hgst_pre_rt,
        oyr_lwst,
        oyr_lwst_dt,
        oyr_lwst_pre_rt,
        pre_open_pric,
        pre_high_pric,
        pre_low_pric,
        base_close_pric,
        upl_pric,
        lst_pric,
        trde_qty_unit,
        uncert_lv,
        comp_adv_tp,
        curr_unit,
        open_pric,
        high_pric,
        low_pric,
        trd_susp_tp,
        base_exrt,
    }
}

us_quote_request!(
    /// [`usa20101`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20101) 미국 주식 현재가와 10단계 호가 요청
    Usa20101Request
);

fields! {
    /// [`usa20101`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20101) 미국 주식 현재가와 10단계 호가 응답
    /// `trde_prica`는 천 달러 단위
    Usa20101Response {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre,
        flu_rt,
        trde_qty,
        trde_prica,
        open_pric,
        high_pric,
        low_pric,
        bid_tm,
        dt,
        pred_pre_sig,
        fpr_sel_bid,
        fpr_buy_bid,
        pre_trde_rt,
        trde_tern_rt,
        sel_1bid,
        sel_2bid,
        sel_3bid,
        sel_4bid,
        sel_5bid,
        sel_6bid,
        sel_7bid,
        sel_8bid,
        sel_9bid,
        sel_10bid,
        buy_1bid,
        buy_2bid,
        buy_3bid,
        buy_4bid,
        buy_5bid,
        buy_6bid,
        buy_7bid,
        buy_8bid,
        buy_9bid,
        buy_10bid,
        sel_1bid_req,
        sel_2bid_req,
        sel_3bid_req,
        sel_4bid_req,
        sel_5bid_req,
        sel_6bid_req,
        sel_7bid_req,
        sel_8bid_req,
        sel_9bid_req,
        sel_10bid_req,
        buy_1bid_req,
        buy_2bid_req,
        buy_3bid_req,
        buy_4bid_req,
        buy_5bid_req,
        buy_6bid_req,
        buy_7bid_req,
        buy_8bid_req,
        buy_9bid_req,
        buy_10bid_req,
        sel_1bid_jub_pre,
        sel_2bid_jub_pre,
        sel_3bid_jub_pre,
        sel_4bid_jub_pre,
        sel_5bid_jub_pre,
        sel_6bid_jub_pre,
        sel_7bid_jub_pre,
        sel_8bid_jub_pre,
        sel_9bid_jub_pre,
        sel_10bid_jub_pre,
        buy_1bid_jub_pre,
        buy_2bid_jub_pre,
        buy_3bid_jub_pre,
        buy_4bid_jub_pre,
        buy_5bid_jub_pre,
        buy_6bid_jub_pre,
        buy_7bid_jub_pre,
        buy_8bid_jub_pre,
        buy_9bid_jub_pre,
        buy_10bid_jub_pre,
        buy_1th_pre_req_pre,
        tot_sel_req,
        sel_bid_tot_req_jub_pre,
        tot_buy_req,
        buy_bid_tot_req_jub_pre,
        netprps_req,
        netslmt_req,
        upl_pric,
        base_pric,
    }
}

us_quote_request!(
    /// [`usa20150`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20150) 미국 주식 체결 상세 내역 요청
    Usa20150Request
);

fields! {
    /// [`usa20150`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20150) 미국 주식 체결 상세 내역 응답 행
    UsExecution {
        cur_prc,
        pred_pre,
        flu_rt,
        trde_qty,
        cntr_tm,
        pred_pre_sig,
    }
}

collection!(
    /// [`usa20150`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20150) 미국 주식 체결 상세 내역 응답
    Usa20150Response,
    result_list,
    UsExecution
);

/// [`usa20151`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20151) 미국 주식 일별 체결 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa20151Request {
    pub stex_tp: UsExchange,

    pub stk_cd: String,

    /// 생략하면 요청에서 제외하는 선택 입력 `base_dt`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_dt: Option<BrokerDate>,
}

impl Usa20151Request {
    /// 전송 전에 종목코드가 비었거나 공백뿐인지 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        nonempty(&self.stk_cd)
    }
}

fields! {
    /// [`usa20151`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20151) 미국 주식 일별 체결 내역 응답 행
    UsDailyQuote {
        dt,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        bus_dt,
    }
}

collection!(
    /// [`usa20151`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20151) 미국 주식 일별 체결 내역 응답
    Usa20151Response,
    result_list,
    UsDailyQuote
);

/// [`usa20590`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20590) 미국 주식 일별 주가 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa20590Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `stex_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<UsExchange>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `base_dt`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub base_dt: Option<BrokerDate>,
}

impl Usa20590Request {
    /// 종목코드를 지정하면 전송 전에 빈 문자열이나 공백뿐인 값인지 검사
    ///
    /// # Errors
    ///
    /// 지정한 종목코드가 비었거나 공백뿐이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(s) = &self.stk_cd {
            nonempty(s)?;
        }
        Ok(())
    }
}

fields! {
    /// [`usa20590`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20590) 미국 주식 일별 주가 응답 행
    UsDailyPrice {
        dt,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        trde_prica,
        open_pric,
        high_pric,
        low_pric,
        base_pric,
        base_open_flu_rt,
        base_high_flu_rt,
        base_low_flu_rt,
        bus_dt,
    }
}

collection!(
    /// [`usa20590`](https://openapi.kiwoom.com/guide/apiGuideContents/33/usa20590) 미국 주식 일별 주가 응답
    Usa20590Response,
    result_list,
    UsDailyPrice
);
