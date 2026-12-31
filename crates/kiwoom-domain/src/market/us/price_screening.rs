//! 미국주식 가격대·급등락·신고저가·갭 조건 조회 계약
//!
//! 숫자 거래소 필터는 공개 페이지마다 설명이 달라 공통 거래소 이름 없이 원본 선택값만 검증

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{
    validation::{decimal_limit, nonnegative_price},
    watchlist::UsWatchItem,
};
use crate::{
    ClientError,
    market::validation::{choice, integer_limit, nonempty},
};

optional_request! {
    /// [`usa20570`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20570) 미국 주식·업종 가격대별 주가 요청
    Usa20570Request {
        stex_tp,
        stk_tp,
        stk_cnd,
        inds_cd,
        trde_qty_tp,
        pric_cnd1,
        pric_cnd2,
        trde_prica_cnd,
    }
}

impl Usa20570Request {
    /// 전송 전에 문서에 명시된 선택값과 가격 상한 검사
    ///
    /// # Errors
    ///
    /// 선택 코드가 허용 목록에 없거나 지정한 두 가격 조건 중 하나라도 정확한 십진수로 읽을 수
    /// 없거나 0~999999.99 범위를 벗어나면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_tp, &["0", "1"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        decimal_limit(&self.pric_cnd1, "999999.99")?;
        decimal_limit(&self.pric_cnd2, "999999.99")?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        Ok(())
    }
}

fields! {
    /// 미국 주식·업종·ETF의 가격대별 주가 응답 행
    ///
    /// * [`usa20570`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20570) 미국 주식·업종 가격대별 주가
    /// * [`usa20571`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20571) 미국 ETF 가격대별 주가
    UsPriceBand {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        sel_bid,
        buy_bid,
        open_pric,
        high_pric,
        low_pric,
    }
}

/// [`usa20570`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20570) 미국 주식·업종 가격대별 주가 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa20570Response {
    /// `stk_num` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_num: Option<String>,

    /// `rising_stk_num` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rising_stk_num: Option<String>,

    /// `flat_stk_num` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flat_stk_num: Option<String>,

    /// `fall_stk_num` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fall_stk_num: Option<String>,

    /// `result_list` 원본 응답 목록
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<UsPriceBand>>,

    /// 타입에 선언되지 않은 브로커 응답 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

optional_request! {
    /// [`usa20571`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20571) 미국 ETF 가격대별 주가 요청
    Usa20571Request {
        stex_tp,
        stk_cnd,
        etf_cat1,
        etf_cat2,
        trde_qty_tp,
        pric_cnd1,
        pric_cnd2,
        trde_prica_cnd,
    }
}

impl Usa20571Request {
    /// 전송 전에 문서에 명시된 선택값과 가격 상한 검사
    ///
    /// # Errors
    ///
    /// 선택 코드가 허용 목록에 없거나 지정한 두 가격 조건 중 하나라도 정확한 십진수로 읽을 수
    /// 없거나 0~999999.99 범위를 벗어나면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        decimal_limit(&self.pric_cnd1, "999999.99")?;
        decimal_limit(&self.pric_cnd2, "999999.99")?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        Ok(())
    }
}

/// [`usa20571`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20571) 미국 ETF 가격대별 주가 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa20571Response {
    /// `stk_num` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_num: Option<String>,

    /// `rising_stk_num` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rising_stk_num: Option<String>,

    /// `flat_stk_num` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flat_stk_num: Option<String>,

    /// `fall_stk_num` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fall_stk_num: Option<String>,

    /// `result_list` 원본 응답 목록
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<UsPriceBand>>,

    /// 타입에 선언되지 않은 브로커 응답 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

optional_request! {
    /// [`usa20930`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20930) 미국 주식·업종 가격 급등락 요청
    Usa20930Request {
        stex_tp,
        stk_tp,
        inds_cd,
        stk_cnd,
        flu_tp,
        tm_tp,
        tm,
        pric_cnd,
        trde_qty_tp,
        trde_prica_cnd,
    }
}

impl Usa20930Request {
    /// 전송 전에 선택값과 `tm_tp`에 따른 `tm` 범위 검사
    ///
    /// # Errors
    ///
    /// - 선택 코드가 허용 목록에 없으면 거부
    /// - 지정한 `tm`은 `tm_tp`가 3이면 1~9 한 자리 코드, 그 외에는 30 이하의 ASCII 숫자열이 아니면
    ///   거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_tp, &["0", "1"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(&self.flu_tp, &["1", "2"])?;
        choice(&self.tm_tp, &["1", "2", "3"])?;
        if self.tm_tp.as_deref() == Some("3") {
            choice(&self.tm, &["1", "2", "3", "4", "5", "6", "7", "8", "9"])?;
        } else {
            integer_limit(self.tm.as_deref(), 30)?;
        }
        choice(
            &self.pric_cnd,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        )?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        Ok(())
    }
}

fields! {
    /// 미국 시장의 가격 급등락 응답 행
    ///
    /// * [`usa20930`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20930) 미국 주식·업종 가격 급등락
    /// * [`usa20931`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20931) 미국 ETF 가격 급등락
    UsPriceSurge {
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        base_pric,
        base_pre,
        acc_trde_qty,
        sdnin_rt,
    }
}

collection!(
    /// [`usa20930`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20930) 미국 주식·업종 가격 급등락 응답
    Usa20930Response,
    result_list,
    UsPriceSurge
);

optional_request! {
    /// [`usa20931`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20931) 미국 ETF 가격 급등락 요청
    Usa20931Request {
        stex_tp,
        etf_cat1,
        etf_cat2,
        stk_cnd,
        flu_tp,
        tm_tp,
        tm,
        pric_cnd,
        trde_qty_tp,
        trde_prica_cnd,
    }
}

impl Usa20931Request {
    /// 전송 전에 선택값과 `tm_tp`에 따른 `tm` 범위 검사
    ///
    /// # Errors
    ///
    /// - 선택 코드가 허용 목록에 없으면 거부
    /// - 지정한 `tm`은 `tm_tp`가 3이면 1~9 한 자리 코드, 그 외에는 30 이하의 ASCII 숫자열이 아니면
    ///   거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(&self.flu_tp, &["1", "2"])?;
        choice(&self.tm_tp, &["1", "2", "3"])?;
        if self.tm_tp.as_deref() == Some("3") {
            choice(&self.tm, &["1", "2", "3", "4", "5", "6", "7", "8", "9"])?;
        } else {
            integer_limit(self.tm.as_deref(), 30)?;
        }
        choice(
            &self.pric_cnd,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        )?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        Ok(())
    }
}

collection!(
    /// [`usa20931`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20931) 미국 ETF 가격 급등락 응답
    Usa20931Response,
    result_list,
    UsPriceSurge
);

/// [`usa20932`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20932) 미국 관심종목 가격 급등락 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa20932Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `stex_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cnd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cnd: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `flu_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub flu_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `tm_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tm_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `tm`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tm: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `pric_cnd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pric_cnd: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `trde_qty_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trde_qty_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `trde_prica_cnd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trde_prica_cnd: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<Vec<UsWatchItem>>,
}

impl Usa20932Request {
    /// 전송 전에 선택값과 `tm_tp`에 따른 `tm` 범위 검사
    /// 관심종목에 입력한 종목코드가 비었거나 공백뿐이면 거부
    ///
    /// # Errors
    ///
    /// - 선택 코드가 허용 목록에 없으면 거부
    /// - 지정한 `tm`은 `tm_tp`가 3이면 1~9 한 자리 코드, 그 외에는 30 이하의 ASCII 숫자열이 아니면
    ///   거부
    /// - 관심종목에 지정한 종목코드가 비었거나 공백뿐이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(&self.flu_tp, &["1", "2"])?;
        choice(&self.tm_tp, &["1", "2", "3"])?;
        if self.tm_tp.as_deref() == Some("3") {
            choice(&self.tm, &["1", "2", "3", "4", "5", "6", "7", "8", "9"])?;
        } else {
            integer_limit(self.tm.as_deref(), 30)?;
        }
        choice(
            &self.pric_cnd,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        )?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        for row in self.stk_cd.iter().flatten() {
            if let Some(code) = &row.stk_cd {
                nonempty(code)?;
            }
        }
        Ok(())
    }
}

fields! {
    /// [`usa20932`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20932) 미국 관심종목 가격 급등락 응답 행
    UsWatchPriceSurge {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        base_pric,
        cur_prc,
        base_pre,
        acc_trde_qty,
        sdnin_rt,
    }
}

collection!(
    /// [`usa20932`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20932) 미국 관심종목 가격 급등락 응답
    Usa20932Response,
    result_list,
    UsWatchPriceSurge
);

optional_request! {
    /// [`usa20970`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20970) 미국 주식·업종 고가·저가 근접 종목 요청
    Usa20970Request {
        stex_tp,
        inds_cd,
        stk_tp,
        high_low_tp,
        alacc_rt,
        stk_cnd,
        pric_cnd_st,
        pric_cnd_ed,
        trde_pric_cnd_st,
        trde_qty_cnd_fr,
    }
}

impl Usa20970Request {
    /// 전송 전에 선택값과 가격 범위 양 끝값의 형식·부호 검사
    ///
    /// # Errors
    ///
    /// 선택 코드가 허용 목록에 없거나 지정한 시작·종료 가격을 정확한 십진수로 읽을 수 없거나
    /// 음수이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_tp, &["0", "1"])?;
        choice(&self.high_low_tp, &["1", "2"])?;
        choice(&self.alacc_rt, &["0.5", "1.0", "1.5", "2.0", "2.5", "3.5"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        nonnegative_price(&self.pric_cnd_st)?;
        nonnegative_price(&self.pric_cnd_ed)?;
        choice(
            &self.trde_pric_cnd_st,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        choice(
            &self.trde_qty_cnd_fr,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        Ok(())
    }
}

fields! {
    /// 미국 시장의 고가·저가 근접 종목 응답 행
    ///
    /// * [`usa20970`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20970) 미국 주식·업종 고가·저가 근접 종목
    /// * [`usa20971`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20971) 미국 ETF 고가·저가 근접 종목
    UsNearHighLow {
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        sel_bid,
        buy_bid,
        high_pric,
        low_pric,
    }
}

collection!(
    /// [`usa20970`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20970) 미국 주식·업종 고가·저가 근접 종목 응답
    Usa20970Response,
    result_list,
    UsNearHighLow
);

optional_request! {
    /// [`usa20971`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20971) 미국 ETF 고가·저가 근접 종목 요청
    Usa20971Request {
        stex_tp,
        etf_cat1,
        etf_cat2,
        high_low_tp,
        alacc_rt,
        stk_cnd,
        pric_cnd_st,
        pric_cnd_ed,
        trde_pric_cnd_st,
        trde_qty_cnd_fr,
    }
}

impl Usa20971Request {
    /// 전송 전에 선택값과 가격 범위 양 끝값의 형식·부호 검사
    ///
    /// # Errors
    ///
    /// 선택 코드가 허용 목록에 없거나 지정한 시작·종료 가격을 정확한 십진수로 읽을 수 없거나
    /// 음수이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.high_low_tp, &["1", "2"])?;
        choice(&self.alacc_rt, &["0.5", "1.0", "1.5", "2.0", "2.5", "3.5"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        nonnegative_price(&self.pric_cnd_st)?;
        nonnegative_price(&self.pric_cnd_ed)?;
        choice(
            &self.trde_pric_cnd_st,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        choice(
            &self.trde_qty_cnd_fr,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        Ok(())
    }
}

collection!(
    /// [`usa20971`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20971) 미국 ETF 고가·저가 근접 종목 응답
    Usa20971Response,
    result_list,
    UsNearHighLow
);

/// [`usa20972`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20972) 미국 관심종목 고가·저가 근접 종목 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa20972Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `stex_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `high_low_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub high_low_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `alacc_rt`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub alacc_rt: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cnd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cnd: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `pric_cnd_st`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pric_cnd_st: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `pric_cnd_ed`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pric_cnd_ed: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `trde_pric_cnd_st`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trde_pric_cnd_st: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `trde_qty_cnd_fr`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trde_qty_cnd_fr: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<Vec<UsWatchItem>>,
}

impl Usa20972Request {
    /// 전송 전에 선택값과 가격 범위 양 끝값의 형식·부호 검사
    /// 관심종목에 입력한 종목코드가 비었거나 공백뿐이면 거부
    ///
    /// # Errors
    ///
    /// - 선택 코드가 허용 목록에 없거나 지정한 시작·종료 가격을 정확한 십진수로 읽을 수 없거나
    ///   음수이면 거부
    /// - 관심종목에 지정한 종목코드가 비었거나 공백뿐이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.high_low_tp, &["1", "2"])?;
        choice(&self.alacc_rt, &["0.5", "1.0", "1.5", "2.0", "2.5", "3.5"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        nonnegative_price(&self.pric_cnd_st)?;
        nonnegative_price(&self.pric_cnd_ed)?;
        choice(
            &self.trde_pric_cnd_st,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        choice(
            &self.trde_qty_cnd_fr,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        for row in self.stk_cd.iter().flatten() {
            if let Some(code) = &row.stk_cd {
                nonempty(code)?;
            }
        }
        Ok(())
    }
}

fields! {
    /// [`usa20972`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20972) 미국 관심종목 고가·저가 근접 종목 응답 행
    /// 가이드상 호가·고가·저가 단위가 관련 시세의 달러와 달리 백분율이므로 원문 유지
    UsWatchNearHighLow {
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        acc_trde_qty,
        tp,
        flu_rt,
        sel_bid,
        buy_bid,
        high_pric,
        low_pric,
    }
}

collection!(
    /// [`usa20972`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20972) 미국 관심종목 고가·저가 근접 종목 응답
    Usa20972Response,
    result_list,
    UsWatchNearHighLow
);

optional_request! {
    /// [`usa24100`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24100) 미국 주식·업종 신고가·신저가 종목 요청
    Usa24100Request {
        stex_tp,
        stk_tp,
        inds_cd,
        stk_cnd,
        ntl_tp,
        high_low_tp,
        dt,
        pric_cnd,
        trde_qty_tp,
        trde_prica_cnd,
    }
}

impl Usa24100Request {
    /// 전송 전에 선택값과 `dt`의 정수 범위 검사
    ///
    /// # Errors
    ///
    /// 선택 코드가 허용 목록에 없거나 지정한 `dt`가 250 이하의 ASCII 숫자열이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_tp, &["0", "1"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(&self.ntl_tp, &["1", "2"])?;
        choice(&self.high_low_tp, &["1", "2"])?;
        integer_limit(self.dt.as_deref(), 250)?;
        choice(
            &self.pric_cnd,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        )?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        Ok(())
    }
}

fields! {
    /// 미국 시장의 신고가·신저가 종목 응답 행
    ///
    /// * [`usa24100`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24100) 미국 주식·업종 신고가·신저가 종목
    /// * [`usa24101`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24101) 미국 ETF 신고가·신저가 종목
    UsNewHighLow {
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        pre_trde_rt,
        sel_bid,
        buy_bid,
        high_pric,
        low_pric,
        pred_trde_qty,
    }
}

collection!(
    /// [`usa24100`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24100) 미국 주식·업종 신고가·신저가 종목 응답
    Usa24100Response,
    result_list,
    UsNewHighLow
);

optional_request! {
    /// [`usa24101`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24101) 미국 ETF 신고가·신저가 종목 요청
    Usa24101Request {
        stex_tp,
        etf_cat1,
        etf_cat2,
        stk_cnd,
        ntl_tp,
        high_low_tp,
        dt,
        pric_cnd,
        trde_qty_tp,
        trde_prica_cnd,
    }
}

impl Usa24101Request {
    /// 전송 전에 선택값과 `dt`의 정수 범위 검사
    ///
    /// # Errors
    ///
    /// 선택 코드가 허용 목록에 없거나 지정한 `dt`가 250 이하의 ASCII 숫자열이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(&self.ntl_tp, &["1", "2"])?;
        choice(&self.high_low_tp, &["1", "2"])?;
        integer_limit(self.dt.as_deref(), 250)?;
        choice(
            &self.pric_cnd,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        )?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        Ok(())
    }
}

collection!(
    /// [`usa24101`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24101) 미국 ETF 신고가·신저가 종목 응답
    Usa24101Response,
    result_list,
    UsNewHighLow
);

optional_request! {
    /// [`usa24140`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24140) 미국 주식·업종 갭 상승·하락 요청
    Usa24140Request {
        stex_tp,
        inds_cd,
        stk_tp,
        sort_tp,
        updown_tp,
        alacc_rt,
        stk_cnd,
        pric_cnd,
        trde_prica_cnd,
        trde_qty_tp,
    }
}

impl Usa24140Request {
    /// 전송 전에 문서에 명시된 선택값 검사
    ///
    /// # Errors
    ///
    /// `stex_tp`·`stk_tp`·`sort_tp`·`updown_tp`·`alacc_rt`·`stk_cnd`·`pric_cnd`·`trde_prica_cnd`·
    /// `trde_qty_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_tp, &["0", "1"])?;
        choice(&self.sort_tp, &["1", "2"])?;
        choice(&self.updown_tp, &["1", "2"])?;
        choice(&self.alacc_rt, &["3", "5", "10", "50", "100", "150", "200"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(
            &self.pric_cnd,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        )?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        Ok(())
    }
}

fields! {
    /// 미국 시장의 갭 상승·하락 응답 행
    ///
    /// * [`usa24140`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24140) 미국 주식·업종 갭 상승·하락
    /// * [`usa24141`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24141) 미국 ETF 갭 상승·하락
    UsGap {
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        open_pric,
        base_close_pric,
        gap_rt,
        pre_high_pric,
        pred_trde_qty,
    }
}

collection!(
    /// [`usa24140`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24140) 미국 주식·업종 갭 상승·하락 응답
    Usa24140Response,
    result_list,
    UsGap
);

optional_request! {
    /// [`usa24141`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24141) 미국 ETF 갭 상승·하락 요청
    Usa24141Request {
        stex_tp,
        etf_cat1,
        etf_cat2,
        sort_tp,
        updown_tp,
        alacc_rt,
        stk_cnd,
        pric_cnd,
        trde_prica_cnd,
        trde_qty_tp,
    }
}

impl Usa24141Request {
    /// 전송 전에 문서에 명시된 선택값 검사
    ///
    /// # Errors
    ///
    /// `stex_tp`·`sort_tp`·`updown_tp`·`alacc_rt`·`stk_cnd`·`pric_cnd`·`trde_prica_cnd`·
    /// `trde_qty_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.sort_tp, &["1", "2"])?;
        choice(&self.updown_tp, &["1", "2"])?;
        choice(&self.alacc_rt, &["3", "5", "10", "50", "100", "150", "200"])?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(
            &self.pric_cnd,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
        )?;
        choice(
            &self.trde_prica_cnd,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000",
            ],
        )?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        Ok(())
    }
}

collection!(
    /// [`usa24141`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24141) 미국 ETF 갭 상승·하락 응답
    Usa24141Response,
    result_list,
    UsGap
);
