//! 국내 순위·신고저가·등락·변동성 조건 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{blank_numeric, required_choice, required_integer};
use crate::ClientError;

required_request! {
    /// [`ka00198`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka00198) 실시간 종목 조회 순위 요청
    Ka00198Request {
        qry_tp: String,
    }
}

impl Ka00198Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `qry_tp`가 1~5 이외의 코드이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.qry_tp, &["1", "2", "3", "4", "5"])?;
        Ok(())
    }
}

fields! {
    /// [`ka00198`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka00198) 실시간 종목 조회 순위 응답 행
    DomesticInquiryRank {
        stk_nm,
        bigd_rank,
        rank_chg,
        rank_chg_sign,
        past_curr_prc,
        base_comp_sign,
        base_comp_chgr,
        prev_base_sign,
        prev_base_chgr,
        dt,
        tm,
        stk_cd,
    }
}

collection!(
    /// [`ka00198`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka00198) 실시간 종목 조회 순위 응답
    Ka00198Response,
    item_inq_rank,
    DomesticInquiryRank
);

/// [`ka10016`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10016) 신고가·신저가 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10016Request {
    pub mrkt_tp: String,

    pub ntl_tp: String,

    pub high_low_close_tp: String,

    pub stk_cnd: String,

    pub trde_qty_tp: String,

    pub crd_cnd: String,

    pub updown_incls: String,

    pub dt: String,

    pub stex_tp: String,
}

impl Ka10016Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 검색 조건 코드가 허용 목록에 없거나 `dt`가 ASCII 숫자 1~3자리가 아니거나 250을 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_choice(&self.ntl_tp, &["1", "2"])?;
        required_choice(&self.high_low_close_tp, &["1", "2"])?;
        required_choice(&self.stk_cnd, &["0", "1", "3", "5", "6", "7", "8"])?;
        required_choice(
            &self.trde_qty_tp,
            &[
                "00000", "00010", "00050", "00100", "00150", "00200", "00300", "00500", "01000",
            ],
        )?;
        required_choice(&self.crd_cnd, &["0", "1", "2", "3", "4", "7", "9"])?;
        required_choice(&self.updown_incls, &["0", "1"])?;
        if self.dt.len() > 3 {
            return Err(ClientError::InvalidRequest(
                "day count exceeds documented length",
            ));
        }
        required_integer(&self.dt, 250)?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10016`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10016) 신고가·신저가 종목 응답 행
    DomesticNewHighLow {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        pred_trde_qty_pre_rt,
        sel_bid,
        buy_bid,
        high_pric,
        low_pric,
    }
}

collection!(
    /// [`ka10016`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10016) 신고가·신저가 종목 응답
    Ka10016Response,
    ntl_pric,
    DomesticNewHighLow
);

/// [`ka10017`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10017) 상한가·하한가 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10017Request {
    pub mrkt_tp: String,

    pub updown_tp: String,

    pub sort_tp: String,

    pub stk_cnd: String,

    pub trde_qty_tp: String,

    pub crd_cnd: String,

    pub trde_gold_tp: String,

    pub stex_tp: String,
}

impl Ka10017Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `mrkt_tp`·`updown_tp`·`sort_tp`·`stk_cnd`·`trde_qty_tp`·`crd_cnd`·`trde_gold_tp`·`stex_tp`
    /// 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_choice(&self.updown_tp, &["1", "2", "3", "4", "5", "6", "7"])?;
        required_choice(&self.sort_tp, &["1", "2", "3"])?;
        required_choice(
            &self.stk_cnd,
            &["0", "1", "3", "4", "5", "6", "7", "8", "9", "10"],
        )?;
        required_choice(
            &self.trde_qty_tp,
            &[
                "00000", "00010", "00050", "00100", "00150", "00200", "00300", "00500", "01000",
            ],
        )?;
        required_choice(&self.crd_cnd, &["0", "1", "2", "3", "4", "7", "9"])?;
        required_choice(&self.trde_gold_tp, &["0", "1", "2", "3", "4", "5", "8"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10017`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10017) 상한가·하한가 종목 응답 행
    DomesticLimitPrice {
        stk_cd,
        stk_infr,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        pred_trde_qty,
        sel_req,
        sel_bid,
        buy_bid,
        buy_req,
        cnt,
    }
}

collection!(
    /// [`ka10017`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10017) 상한가·하한가 종목 응답
    Ka10017Response,
    updown_pric,
    DomesticLimitPrice
);

/// [`ka10018`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10018) 고가·저가 근접 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10018Request {
    pub high_low_tp: String,

    pub alacc_rt: String,

    pub mrkt_tp: String,

    pub trde_qty_tp: String,

    pub stk_cnd: String,

    pub crd_cnd: String,

    pub stex_tp: String,
}

impl Ka10018Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `high_low_tp`·`alacc_rt`·`mrkt_tp`·`trde_qty_tp`·`stk_cnd`·`crd_cnd`·`stex_tp` 중 허용
    /// 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.high_low_tp, &["1", "2"])?;
        required_choice(&self.alacc_rt, &["05", "10", "15", "20", "25", "30"])?;
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_choice(
            &self.trde_qty_tp,
            &[
                "00000", "00010", "00050", "00100", "00150", "00200", "00300", "00500", "01000",
            ],
        )?;
        required_choice(&self.stk_cnd, &["0", "1", "3", "5", "6", "7", "8"])?;
        required_choice(&self.crd_cnd, &["0", "1", "2", "3", "4", "7", "9"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10018`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10018) 고가·저가 근접 종목 응답 행
    DomesticNearHighLow {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        sel_bid,
        buy_bid,
        tdy_high_pric,
        tdy_low_pric,
    }
}

collection!(
    /// [`ka10018`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10018) 고가·저가 근접 종목 응답
    Ka10018Response,
    high_low_pric_alacc,
    DomesticNearHighLow
);

/// [`ka10019`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10019) 가격 급등락 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10019Request {
    pub mrkt_tp: String,

    pub flu_tp: String,

    pub tm_tp: String,

    pub tm: String,

    pub trde_qty_tp: String,

    pub stk_cnd: String,

    pub crd_cnd: String,

    pub pric_cnd: String,

    pub updown_incls: String,

    pub stex_tp: String,
}

impl Ka10019Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 검색 조건 코드가 허용 목록에 없거나 `tm`이 ASCII 숫자 1~2자리가 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["000", "001", "101", "201"])?;
        required_choice(&self.flu_tp, &["1", "2"])?;
        required_choice(&self.tm_tp, &["1", "2"])?;
        required_integer(&self.tm, 99)?;
        if self.tm.len() > 2 {
            return Err(ClientError::InvalidRequest("tm exceeds 2 digits"));
        }
        required_choice(
            &self.trde_qty_tp,
            &[
                "00000", "00010", "00050", "00100", "00150", "00200", "00300", "00500", "01000",
            ],
        )?;
        required_choice(&self.stk_cnd, &["0", "1", "3", "5", "6", "7", "8"])?;
        required_choice(&self.crd_cnd, &["0", "1", "2", "3", "4", "7", "9"])?;
        required_choice(&self.pric_cnd, &["0", "1", "2", "3", "4", "5", "8"])?;
        required_choice(&self.updown_incls, &["0", "1"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10019`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10019) 가격 급등락 종목 응답 행
    DomesticPriceSurge {
        stk_cd,
        stk_cls,
        stk_nm,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        base_pric,
        cur_prc,
        base_pre,
        trde_qty,
        jmp_rt,
    }
}

collection!(
    /// [`ka10019`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10019) 가격 급등락 종목 응답
    Ka10019Response,
    pric_jmpflu,
    DomesticPriceSurge
);

/// [`ka10024`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10024) 거래량 갱신 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10024Request {
    pub mrkt_tp: String,

    pub cycle_tp: String,

    pub trde_qty_tp: String,

    pub stex_tp: String,
}

impl Ka10024Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `mrkt_tp`·`cycle_tp`·`trde_qty_tp`·`stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_choice(&self.cycle_tp, &["5", "10", "20", "60", "250"])?;
        required_choice(
            &self.trde_qty_tp,
            &["5", "10", "50", "100", "200", "300", "500", "1000"],
        )?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10024`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10024) 거래량 갱신 종목 응답 행
    DomesticVolumeUpdate {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        prev_trde_qty,
        now_trde_qty,
        sel_bid,
        buy_bid,
    }
}

collection!(
    /// [`ka10024`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10024) 거래량 갱신 종목 응답
    Ka10024Response,
    trde_qty_updt,
    DomesticVolumeUpdate
);

/// [`ka10025`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10025) 매물대 집중 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10025Request {
    pub mrkt_tp: String,

    pub prps_cnctr_rt: String,

    pub cur_prc_entry: String,

    pub prpscnt: String,

    pub cycle_tp: String,

    pub stex_tp: String,
}

impl Ka10025Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 검색 조건 코드가 허용 목록에 없거나 `prps_cnctr_rt`가 ASCII 숫자 1~3자리가 아니거나 100을
    ///   넘으면 거부
    /// - `prpscnt`가 ASCII 숫자 1~2자리가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_integer(&self.prps_cnctr_rt, 100)?;
        if self.prps_cnctr_rt.len() > 3 {
            return Err(ClientError::InvalidRequest(
                "prps_cnctr_rt exceeds 3 digits",
            ));
        }
        required_choice(&self.cur_prc_entry, &["0", "1"])?;
        required_integer(&self.prpscnt, 99)?;
        if self.prpscnt.len() > 2 {
            return Err(ClientError::InvalidRequest("prpscnt exceeds 2 digits"));
        }
        required_choice(&self.cycle_tp, &["50", "100", "150", "200", "250", "300"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10025`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10025) 매물대 집중 종목 응답 행
    DomesticConcentratedSupply {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        now_trde_qty,
        pric_strt,
        pric_end,
        prps_qty,
        prps_rt,
    }
}

collection!(
    /// [`ka10025`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10025) 매물대 집중 종목 응답
    Ka10025Response,
    prps_cnctr,
    DomesticConcentratedSupply
);

/// [`ka10026`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10026) 고PER·저PER 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10026Request {
    pub pertp: String,

    pub stex_tp: String,
}

impl Ka10026Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `pertp`·`stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.pertp, &["1", "2", "3", "4", "5", "6"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10026`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10026) 고PER·저PER 종목 응답 행
    DomesticValuationRank {
        stk_cd,
        stk_nm,
        per,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        now_trde_qty,
        sel_bid,
    }
}

collection!(
    /// [`ka10026`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10026) 고PER·저PER 종목 응답
    Ka10026Response,
    high_low_per,
    DomesticValuationRank
);

/// [`ka10028`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10028) 시가 대비 등락률 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10028Request {
    pub sort_tp: String,

    pub trde_qty_cnd: String,

    pub mrkt_tp: String,

    pub updown_incls: String,

    pub stk_cnd: String,

    pub crd_cnd: String,

    pub trde_prica_cnd: String,

    pub flu_cnd: String,

    pub stex_tp: String,
}

impl Ka10028Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `sort_tp`·`trde_qty_cnd`·`mrkt_tp`·`updown_incls`·`stk_cnd`·`crd_cnd`·`trde_prica_cnd`·
    /// `flu_cnd`·`stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.sort_tp, &["1", "2", "3", "4"])?;
        required_choice(
            &self.trde_qty_cnd,
            &["0000", "0010", "0050", "0100", "0500", "1000"],
        )?;
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_choice(&self.updown_incls, &["0", "1"])?;
        required_choice(
            &self.stk_cnd,
            &["0", "1", "3", "4", "5", "6", "7", "8", "9"],
        )?;
        required_choice(&self.crd_cnd, &["0", "1", "2", "3", "4", "7", "9"])?;
        required_choice(
            &self.trde_prica_cnd,
            &[
                "0", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        required_choice(&self.flu_cnd, &["1", "2"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10028`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10028) 시가 대비 등락률 응답 행
    DomesticRelativeOpen {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        open_pric,
        high_pric,
        low_pric,
        open_pric_pre,
        now_trde_qty,
        cntr_str,
    }
}

collection!(
    /// [`ka10028`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10028) 시가 대비 등락률 응답
    Ka10028Response,
    open_pric_pre_flu_rt,
    DomesticRelativeOpen
);

/// [`ka10054`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10054) 변동성 완화장치 발동 종목 요청
/// `skip_stk`는 가이드에 나열된 순서대로 지정하는 제외 조건
/// 거래량·거래대금 조건을 꺼도 SDK는 경곗값 입력을 허용하며 서버 수용 여부는 미확인
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10054Request {
    pub mrkt_tp: String,

    pub bf_mkrt_tp: String,

    pub motn_tp: String,

    pub skip_stk: String,

    pub trde_qty_tp: String,

    pub min_trde_qty: String,

    pub max_trde_qty: String,

    pub trde_prica_tp: String,

    pub min_trde_prica: String,

    pub max_trde_prica: String,

    pub motn_drc: String,

    pub stex_tp: String,

    /// `stk_cd` 선택 입력
    ///
    /// 값을 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Ka10054Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 검색 조건 코드가 허용 목록에 없거나 `skip_stk`가 0과 1로 된 9자리가 아니거나 종목코드가
    ///   20바이트를 넘으면 거부
    /// - 거래량·거래대금은 각각 12·10바이트를 넘으면 거부
    /// - 빈 값이나 공백뿐인 값은 허용하고 그 외에는 ASCII 숫자만 허용
    /// - 두 조건의 상한값이 각각 1억을 넘어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_choice(&self.bf_mkrt_tp, &["0"])?;
        required_choice(&self.motn_tp, &["0", "1", "2", "3"])?;
        if self.skip_stk.len() != 9 || !self.skip_stk.bytes().all(|b| b == b'0' || b == b'1') {
            return Err(ClientError::InvalidRequest(
                "skip_stk must be nine binary flags",
            ));
        }
        required_choice(&self.trde_qty_tp, &["0", "1"])?;
        blank_numeric(&self.min_trde_qty, None, 12)?;
        blank_numeric(&self.max_trde_qty, Some(100000000), 12)?;
        required_choice(&self.trde_prica_tp, &["0", "1"])?;
        blank_numeric(&self.min_trde_prica, None, 10)?;
        blank_numeric(&self.max_trde_prica, Some(100000000), 10)?;
        required_choice(&self.motn_drc, &["0", "1", "2"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        if self.stk_cd.as_ref().is_some_and(|s| s.len() > 20) {
            return Err(ClientError::InvalidRequest(
                "stock code exceeds documented length",
            ));
        }
        Ok(())
    }
}

fields! {
    /// [`ka10054`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10054) 변동성 완화장치 발동 종목 응답 행
    DomesticViActivation {
        stk_cd,
        stk_nm,
        acc_trde_qty,
        motn_pric,
        dynm_dispty_rt,
        trde_cntr_proc_time,
        virelis_time,
        viaplc_tp,
        dynm_stdpc,
        static_stdpc,
        static_dispty_rt,
        open_pric_pre_flu_rt,
        vimotn_cnt,
        stex_tp,
    }
}

collection!(
    /// [`ka10054`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10054) 변동성 완화장치 발동 종목 응답
    Ka10054Response,
    motn_stk,
    DomesticViActivation
);
