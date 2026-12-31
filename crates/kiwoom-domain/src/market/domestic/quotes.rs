//! 국내 호가·체결·시세와 체결강도 조회 계약

use std::collections::BTreeMap;

use chrono::NaiveTime;
use serde::{Deserialize, Serialize};

use super::validation::{domestic_stock_with_suffix, required_choice};
use crate::{
    ClientError,
    dates::BrokerDate,
    market::validation::{bounded, nonempty},
};

// 생략과 빈 문자열 허용
// 비어 있지 않은 값만 HHMM 형식 검사
fn hour_minute(v: &Option<String>) -> Result<(), ClientError> {
    if let Some(s) = v
        && !s.is_empty()
        && (s.len() != 4
            || !s.bytes().all(|b| b.is_ascii_digit())
            || NaiveTime::parse_from_str(s, "%H%M").is_err())
    {
        return Err(ClientError::InvalidRequest("time must be empty or HHMM"));
    }
    Ok(())
}

stock_request!(
    /// [`ka10002`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10002) 주식 거래원 조회 요청
    Ka10002Request,
    20
);

fields! {
    /// [`ka10002`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10002) 주식 거래원 조회 응답
    Ka10002Response {
        stk_cd,
        stk_nm,
        cur_prc,
        flu_smbol,
        base_pric,
        pred_pre,
        flu_rt,
        sel_trde_ori_nm_1,
        sel_trde_ori_1,
        sel_trde_qty_1,
        buy_trde_ori_nm_1,
        buy_trde_ori_1,
        buy_trde_qty_1,
        sel_trde_ori_nm_2,
        sel_trde_ori_2,
        sel_trde_qty_2,
        buy_trde_ori_nm_2,
        buy_trde_ori_2,
        buy_trde_qty_2,
        sel_trde_ori_nm_3,
        sel_trde_ori_3,
        sel_trde_qty_3,
        buy_trde_ori_nm_3,
        buy_trde_ori_3,
        buy_trde_qty_3,
        sel_trde_ori_nm_4,
        sel_trde_ori_4,
        sel_trde_qty_4,
        buy_trde_ori_nm_4,
        buy_trde_ori_4,
        buy_trde_qty_4,
        sel_trde_ori_nm_5,
        sel_trde_ori_5,
        sel_trde_qty_5,
        buy_trde_ori_nm_5,
        buy_trde_ori_5,
        buy_trde_qty_5,
    }
}

stock_request!(
    /// [`ka10003`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10003) 주식 체결 정보 요청
    Ka10003Request,
    20
);

fields! {
    /// 국내 주식 체결 내역 응답 행
    ///
    /// * [`ka10003`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10003) 주식 체결 정보
    /// * [`ka10084`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10084) 당일·전일 체결 내역
    DomesticExecution {
        tm,
        cur_prc,
        pred_pre,
        pre_rt,
        pri_sel_bid_unit,
        pri_buy_bid_unit,
        cntr_trde_qty,
        sign,
        acc_trde_qty,
        acc_trde_prica,
        cntr_str,
        stex_tp,
    }
}

collection!(
    /// [`ka10003`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10003) 주식 체결 정보 응답
    Ka10003Response,
    cntr_infr,
    DomesticExecution
);

/// [`ka10084`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10084) 당일·전일 체결 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10084Request {
    pub stk_cd: String,

    pub tdy_pred: String,

    pub tic_min: String,

    /// 빈 문자열은 현재 시각을 뜻하며 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tm: Option<String>,
}

impl Ka10084Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 종목코드가 비었거나 공백뿐이거나 20자를 넘거나 `tdy_pred`가 1·2, `tic_min`이 0·1 이외의
    ///   값이면 거부
    /// - 비어 있지 않은 `tm`이 유효한 `HHMM` 시각이 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        required_choice(&self.tdy_pred, &["1", "2"])?;
        required_choice(&self.tic_min, &["0", "1"])?;
        hour_minute(&self.tm)?;
        Ok(())
    }
}

collection!(
    /// [`ka10084`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10084) 당일·전일 체결 내역 응답
    Ka10084Response,
    tdy_pred_cntr,
    DomesticExecution
);

stock_request!(
    /// [`ka10004`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10004) 주식 호가 요청
    Ka10004Request,
    20
);

fields! {
    /// [`ka10004`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10004) 주식 호가 응답
    Ka10004Response {
        bid_req_base_tm,
        sel_10th_pre_req_pre,
        sel_10th_pre_req,
        sel_10th_pre_bid,
        sel_9th_pre_req_pre,
        sel_9th_pre_req,
        sel_9th_pre_bid,
        sel_8th_pre_req_pre,
        sel_8th_pre_req,
        sel_8th_pre_bid,
        sel_7th_pre_req_pre,
        sel_7th_pre_req,
        sel_7th_pre_bid,
        sel_6th_pre_req_pre,
        sel_6th_pre_req,
        sel_6th_pre_bid,
        sel_5th_pre_req_pre,
        sel_5th_pre_req,
        sel_5th_pre_bid,
        sel_4th_pre_req_pre,
        sel_4th_pre_req,
        sel_4th_pre_bid,
        sel_3th_pre_req_pre,
        sel_3th_pre_req,
        sel_3th_pre_bid,
        sel_2th_pre_req_pre,
        sel_2th_pre_req,
        sel_2th_pre_bid,
        sel_1th_pre_req_pre,
        sel_fpr_req,
        sel_fpr_bid,
        buy_fpr_bid,
        buy_fpr_req,
        buy_1th_pre_req_pre,
        buy_2th_pre_bid,
        buy_2th_pre_req,
        buy_2th_pre_req_pre,
        buy_3th_pre_bid,
        buy_3th_pre_req,
        buy_3th_pre_req_pre,
        buy_4th_pre_bid,
        buy_4th_pre_req,
        buy_4th_pre_req_pre,
        buy_5th_pre_bid,
        buy_5th_pre_req,
        buy_5th_pre_req_pre,
        buy_6th_pre_bid,
        buy_6th_pre_req,
        buy_6th_pre_req_pre,
        buy_7th_pre_bid,
        buy_7th_pre_req,
        buy_7th_pre_req_pre,
        buy_8th_pre_bid,
        buy_8th_pre_req,
        buy_8th_pre_req_pre,
        buy_9th_pre_bid,
        buy_9th_pre_req,
        buy_9th_pre_req_pre,
        buy_10th_pre_bid,
        buy_10th_pre_req,
        buy_10th_pre_req_pre,
        tot_sel_req_jub_pre,
        tot_sel_req,
        tot_buy_req,
        tot_buy_req_jub_pre,
        ovt_sel_req_pre,
        ovt_sel_req,
        ovt_buy_req,
        ovt_buy_req_pre,
    }
}

stock_request!(
    /// [`ka10005`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10005) 일·주·월·시·분 단위 주가 요청
    Ka10005Request,
    20
);

fields! {
    /// [`ka10005`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10005) 일·주·월·시·분 단위 주가 응답 행
    DomesticPeriod {
        date,
        open_pric,
        high_pric,
        low_pric,
        close_pric,
        pre,
        flu_rt,
        trde_qty,
        trde_prica,
        for_poss,
        for_wght,
        for_netprps,
        orgn_netprps,
        ind_netprps,
        crd_remn_rt,
        frgn,
        prm,
    }
}

collection!(
    /// [`ka10005`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10005) 일·주·월·시·분 단위 주가 응답
    Ka10005Response,
    stk_ddwkmm,
    DomesticPeriod
);

stock_request!(
    /// [`ka10006`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10006) 시간·분 단위 주가 요청
    Ka10006Request,
    20
);

fields! {
    /// [`ka10006`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10006) 시간·분 단위 주가 응답
    Ka10006Response {
        date,
        open_pric,
        high_pric,
        low_pric,
        close_pric,
        pre,
        flu_rt,
        trde_qty,
        trde_prica,
        cntr_str,
    }
}

required_request! {
    /// [`ka10015`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10015) 일별 거래 상세 내역 요청
    /// `strt_dt` 설명은 `YYYMMDD`이나 길이 8과 응답 형식에 맞춰 `YYYYMMDD` 사용
    Ka10015Request {
        stk_cd: String,
        strt_dt: BrokerDate,
    }
}

impl Ka10015Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이거나 20자를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        Ok(())
    }
}

fields! {
    /// [`ka10015`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10015) 일별 거래 상세 내역 응답 행
    DomesticDailyTrade {
        dt,
        close_pric,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        trde_prica,
        bf_mkrt_trde_qty,
        bf_mkrt_trde_wght,
        opmr_trde_qty,
        opmr_trde_wght,
        af_mkrt_trde_qty,
        af_mkrt_trde_wght,
        tot_3,
        prid_trde_qty,
        cntr_str,
        for_poss,
        for_wght,
        for_netprps,
        orgn_netprps,
        ind_netprps,
        frgn,
        crd_remn_rt,
        prm,
        bf_mkrt_trde_prica,
        bf_mkrt_trde_prica_wght,
        opmr_trde_prica,
        opmr_trde_prica_wght,
        af_mkrt_trde_prica,
        af_mkrt_trde_prica_wght,
    }
}

collection!(
    /// [`ka10015`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10015) 일별 거래 상세 내역 응답
    Ka10015Response,
    daly_trde_dtl,
    DomesticDailyTrade
);

required_request! {
    /// [`ka10055`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10055) 당일·전일 체결량 요청
    Ka10055Request {
        stk_cd: String,
        tdy_pred: String,
    }
}

impl Ka10055Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이거나 20자를 넘거나 `tdy_pred`가 1·2 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        required_choice(&self.tdy_pred, &["1", "2"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10055`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10055) 당일·전일 체결량 응답 행
    DomesticTodayPreviousExecution {
        cntr_tm,
        cntr_pric,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        cntr_qty,
        acc_trde_qty,
        acc_trde_prica,
    }
}

collection!(
    /// [`ka10055`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10055) 당일·전일 체결량 응답
    Ka10055Response,
    tdy_pred_cntr_qty,
    DomesticTodayPreviousExecution
);

required_request! {
    /// [`ka10011`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10011) 신주인수권 전체 시세 요청
    Ka10011Request {
        newstk_recvrht_tp: String,
    }
}

impl Ka10011Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `newstk_recvrht_tp`가 `00`·`05`·`07` 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.newstk_recvrht_tp, &["00", "05", "07"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10011`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10011) 신주인수권 전체 시세 응답 행
    DomesticRightsQuote {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        fpr_sel_bid,
        fpr_buy_bid,
        acc_trde_qty,
        open_pric,
        high_pric,
        low_pric,
    }
}

collection!(
    /// [`ka10011`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10011) 신주인수권 전체 시세 응답
    Ka10011Response,
    newstk_recvrht_mrpr,
    DomesticRightsQuote
);

required_request! {
    /// [`ka10086`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10086) 일별 주가 요청
    Ka10086Request {
        stk_cd: String,
        qry_dt: BrokerDate,
        indc_tp: String,
    }
}

impl Ka10086Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이거나 20자를 넘거나 `indc_tp`가 0·1 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        required_choice(&self.indc_tp, &["0", "1"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10086`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10086) 일별 주가 응답 행
    /// `krx_after_*`는 KRX 정규장 종가와 전일 대비 기호·금액·등락률
    DomesticDailyStockPrice {
        date,
        open_pric,
        high_pric,
        low_pric,
        close_pric,
        pred_rt,
        flu_rt,
        trde_qty,
        amt_mn,
        crd_rt,
        ind,
        orgn,
        for_qty,
        frgn,
        prm,
        for_rt,
        for_poss,
        for_wght,
        for_netprps,
        orgn_netprps,
        ind_netprps,
        crd_remn_rt,
        krx_after_pric,
        krx_after_pred_pre_sig,
        krx_after_pred_pre,
        krx_after_flu_rt,
    }
}

collection!(
    /// [`ka10086`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10086) 일별 주가 응답
    Ka10086Response,
    daly_stkpc,
    DomesticDailyStockPrice
);

/// [`ka10095`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10095) 지정 종목 정보 요청
/// 표에는 `String []`로 적혀 있으나 설명과 예시에 따라 `|`로 구분한 문자열 하나를 전송
/// 서버의 배열 허용 여부와 별도 종목 수 제한은 미확인
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10095Request {
    pub stk_cd: String,
}

impl Ka10095Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `stk_cd` 전체가 20자를 넘거나 구분자 `|`로 나눈 코드 중 빈 값이나 공백뿐인 값이 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        for code in self.stk_cd.split("|") {
            nonempty(code)?;
        }
        Ok(())
    }
}

fields! {
    /// [`ka10095`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10095) 지정 종목 정보 응답 행
    DomesticSpecifiedStock {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        base_pric,
        trde_qty,
        trde_prica,
        cntr_qty,
        cntr_str,
        pred_trde_qty_pre,
        sel_bid,
        buy_bid,
        sel_1th_bid,
        sel_2th_bid,
        sel_3th_bid,
        sel_4th_bid,
        sel_5th_bid,
        buy_1th_bid,
        buy_2th_bid,
        buy_3th_bid,
        buy_4th_bid,
        buy_5th_bid,
        upl_pric,
        lst_pric,
        open_pric,
        high_pric,
        low_pric,
        close_pric,
        cntr_tm,
        exp_cntr_pric,
        exp_cntr_qty,
        cap,
        fav,
        mac,
        stkcnt,
        bid_tm,
        dt,
        pri_sel_req,
        pri_buy_req,
        pri_sel_cnt,
        pri_buy_cnt,
        tot_sel_req,
        tot_buy_req,
        tot_sel_cnt,
        tot_buy_cnt,
        prty,
        gear,
        pl_qutr,
        cap_support,
        elwexec_pric,
        cnvt_rt,
        elwexpr_dt,
        cntr_engg,
        cntr_pred_pre,
        theory_pric,
        innr_vltl,
        delta,
        gam,
        theta,
        vega,
        law,
    }
}

collection!(
    /// [`ka10095`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10095) 지정 종목 정보 응답
    Ka10095Response,
    atn_stk_infr,
    DomesticSpecifiedStock
);

stock_request!(
    /// [`ka10007`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10007) 주식 시세표 요청
    Ka10007Request,
    20
);

fields! {
    /// [`ka10007`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10007) 주식 시세표 응답
    Ka10007Response {
        stk_nm,
        stk_cd,
        date,
        tm,
        pred_close_pric,
        pred_trde_qty,
        upl_pric,
        lst_pric,
        pred_trde_prica,
        flo_stkcnt,
        cur_prc,
        smbol,
        flu_rt,
        pred_rt,
        open_pric,
        high_pric,
        low_pric,
        cntr_qty,
        trde_qty,
        trde_prica,
        exp_cntr_pric,
        exp_cntr_qty,
        exp_sel_pri_bid,
        exp_buy_pri_bid,
        trde_strt_dt,
        exec_pric,
        hgst_pric,
        lwst_pric,
        hgst_pric_dt,
        lwst_pric_dt,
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
        sel_1bid_cnt,
        sel_2bid_cnt,
        sel_3bid_cnt,
        sel_4bid_cnt,
        sel_5bid_cnt,
        buy_1bid_cnt,
        buy_2bid_cnt,
        buy_3bid_cnt,
        buy_4bid_cnt,
        buy_5bid_cnt,
        lpsel_1bid_req,
        lpsel_2bid_req,
        lpsel_3bid_req,
        lpsel_4bid_req,
        lpsel_5bid_req,
        lpsel_6bid_req,
        lpsel_7bid_req,
        lpsel_8bid_req,
        lpsel_9bid_req,
        lpsel_10bid_req,
        lpbuy_1bid_req,
        lpbuy_2bid_req,
        lpbuy_3bid_req,
        lpbuy_4bid_req,
        lpbuy_5bid_req,
        lpbuy_6bid_req,
        lpbuy_7bid_req,
        lpbuy_8bid_req,
        lpbuy_9bid_req,
        lpbuy_10bid_req,
        tot_buy_req,
        tot_sel_req,
        tot_buy_cnt,
        tot_sel_cnt,
    }
}

/// [`ka10046`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10046) 시간별 체결 강도 추이 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10046Request {
    pub stk_cd: String,
}

impl Ka10046Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 ASCII 숫자 6자리 또는 그 뒤에 `_NX`나 `_AL`을 붙인 형식이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        domestic_stock_with_suffix(&self.stk_cd)
    }
}

fields! {
    /// [`ka10046`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10046) 시간별 체결 강도 추이 응답 행
    DomesticExecutionStrengthTime {
        cntr_tm,
        cur_prc,
        pred_pre,
        pred_pre_sig,
        flu_rt,
        trde_qty,
        acc_trde_prica,
        acc_trde_qty,
        cntr_str,
        cntr_str_5min,
        cntr_str_20min,
        cntr_str_60min,
        stex_tp,
    }
}

collection!(
    /// [`ka10046`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10046) 시간별 체결 강도 추이 응답
    Ka10046Response,
    cntr_str_tm,
    DomesticExecutionStrengthTime
);

/// [`ka10047`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10047) 일별 체결 강도 추이 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10047Request {
    pub stk_cd: String,
}

impl Ka10047Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 ASCII 숫자 6자리 또는 그 뒤에 `_NX`나 `_AL`을 붙인 형식이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        domestic_stock_with_suffix(&self.stk_cd)
    }
}

fields! {
    /// [`ka10047`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10047) 일별 체결 강도 추이 응답 행
    /// `cntr_str_5min`·`cntr_str_20min`·`cntr_str_60min`의 접미사는 분 단위로 보이지만 가이드 설명은 일 단위
    DomesticExecutionStrengthDate {
        dt,
        cur_prc,
        pred_pre,
        pred_pre_sig,
        flu_rt,
        trde_qty,
        acc_trde_prica,
        acc_trde_qty,
        cntr_str,
        cntr_str_5min,
        cntr_str_20min,
        cntr_str_60min,
    }
}

collection!(
    /// [`ka10047`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10047) 일별 체결 강도 추이 응답
    Ka10047Response,
    cntr_str_daly,
    DomesticExecutionStrengthDate
);
