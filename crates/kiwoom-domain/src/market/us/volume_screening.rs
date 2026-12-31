//! 미국주식 거래량·호가 잔량·매물대 조건 조회 계약
//!
//! 숫자 거래소 필터는 공개 페이지마다 설명이 달라 공통 거래소 이름 없이 원본 선택값만 검증

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{validation::decimal_limit, watchlist::UsWatchItem};
use crate::{
    ClientError,
    market::validation::{choice, integer_limit, nonempty},
};

optional_request! {
    /// [`usa20520`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20520) 미국 주식·업종 거래량 급등락 요청
    Usa20520Request {
        stex_tp,
        inds_cd,
        tm,
        stk_tp,
        stk_cnd,
        pric_cnd,
        trde_prica_cnd,
        trde_qty_tp,
    }
}

impl Usa20520Request {
    /// 전송 전에 문서에 명시된 선택값 검사
    ///
    /// # Errors
    ///
    /// `stex_tp`·`tm`·`stk_tp`·`stk_cnd`·`pric_cnd`·`trde_prica_cnd`·`trde_qty_tp` 중 허용 목록에
    /// 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.tm, &["5", "10", "20", "30"])?;
        choice(&self.stk_tp, &["0", "1"])?;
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
    /// 미국 시장의 거래량 급등락 응답 행
    ///
    /// * [`usa20520`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20520) 미국 주식·업종 거래량 급등락
    /// * [`usa20521`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20521) 미국 ETF 거래량 급등락
    UsVolumeSurge {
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
        acc_trde_qty,
        sdnin_rt,
        sel_bid,
        buy_bid,
    }
}

collection!(
    /// [`usa20520`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20520) 미국 주식·업종 거래량 급등락 응답
    Usa20520Response,
    result_list,
    UsVolumeSurge
);

optional_request! {
    /// [`usa20521`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20521) 미국 ETF 거래량 급등락 요청
    Usa20521Request {
        stex_tp,
        tm,
        etf_cat1,
        etf_cat2,
        stk_cnd,
        pric_cnd,
        trde_prica_cnd,
        trde_qty_tp,
    }
}

impl Usa20521Request {
    /// 전송 전에 문서에 명시된 선택값 검사
    ///
    /// # Errors
    ///
    /// `stex_tp`·`tm`·`stk_cnd`·`pric_cnd`·`trde_prica_cnd`·`trde_qty_tp` 중 허용 목록에 없는
    /// 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.tm, &["5", "10", "20", "30"])?;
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
    /// [`usa20521`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20521) 미국 ETF 거래량 급등락 응답
    Usa20521Response,
    result_list,
    UsVolumeSurge
);

optional_request! {
    /// [`usa23400`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23400) 미국 주식·업종 거래량 갱신 종목 요청
    /// 이 요청의 `stk_cd`는 업종 필터이고 `usa23402`에서는 관심종목 배열
    /// `stk_tp`와 업종 필터의 조합은 검사하지 않으며 서버 허용 범위는 미확인
    Usa23400Request {
        stex_tp,
        stk_cd,
        trde_qty_tp,
        stk_tp,
        stk_cnd,
        pric_cnd,
        trde_prica_cnd,
        dt_tp,
    }
}

impl Usa23400Request {
    /// 전송 전에 문서에 명시된 선택값 검사
    ///
    /// # Errors
    ///
    /// `stex_tp`·`trde_qty_tp`·`stk_tp`·`stk_cnd`·`pric_cnd`·`trde_prica_cnd`·`dt_tp` 중 허용
    /// 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
        choice(&self.stk_tp, &["0", "1"])?;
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
        choice(&self.dt_tp, &["5", "10", "20", "60", "250"])?;
        Ok(())
    }
}

fields! {
    /// 미국 시장의 거래량 갱신 종목 응답 행
    ///
    /// * [`usa23400`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23400) 미국 주식·업종 거래량 갱신 종목
    /// * [`usa23401`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23401) 미국 ETF 거래량 갱신 종목
    /// * [`usa23402`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23402) 미국 관심종목 거래량 갱신 종목
    UsVolumeUpdate {
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        prev_trde_qty,
        acc_trde_qty,
        sel_bid,
        buy_bid,
    }
}

collection!(
    /// [`usa23400`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23400) 미국 주식·업종 거래량 갱신 종목 응답
    Usa23400Response,
    result_list,
    UsVolumeUpdate
);

optional_request! {
    /// [`usa23401`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23401) 미국 ETF 거래량 갱신 종목 요청
    Usa23401Request {
        stex_tp,
        etf_cat1,
        etf_cat2,
        trde_qty_tp,
        stk_cnd,
        pric_cnd,
        trde_prica_cnd,
        dt_tp,
    }
}

impl Usa23401Request {
    /// 전송 전에 문서에 명시된 선택값 검사
    ///
    /// # Errors
    ///
    /// `stex_tp`·`trde_qty_tp`·`stk_cnd`·`pric_cnd`·`trde_prica_cnd`·`dt_tp` 중 허용 목록에 없는
    /// 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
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
        choice(&self.dt_tp, &["5", "10", "20", "60", "250"])?;
        Ok(())
    }
}

collection!(
    /// [`usa23401`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23401) 미국 ETF 거래량 갱신 종목 응답
    Usa23401Response,
    result_list,
    UsVolumeUpdate
);

/// [`usa23402`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23402) 미국 관심종목 거래량 갱신 종목 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa23402Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `stex_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `trde_qty_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trde_qty_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cnd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cnd: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `pric_cnd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pric_cnd: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `trde_prica_cnd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trde_prica_cnd: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `dt_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dt_tp: Option<String>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<Vec<UsWatchItem>>,
}

impl Usa23402Request {
    /// 전송 전에 문서에 명시된 선택값 검사
    /// 관심종목에 입력한 종목코드가 비었거나 공백뿐이면 거부
    ///
    /// # Errors
    ///
    /// - `stex_tp`·`trde_qty_tp`·`stk_cnd`·`pric_cnd`·`trde_prica_cnd`·`dt_tp` 중 허용 목록에 없는
    ///   코드가 있으면 거부
    /// - 관심종목에 지정한 종목코드가 비었거나 공백뿐이어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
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
        choice(&self.dt_tp, &["5", "10", "20", "60", "250"])?;
        for row in self.stk_cd.iter().flatten() {
            if let Some(code) = &row.stk_cd {
                nonempty(code)?;
            }
        }
        Ok(())
    }
}

collection!(
    /// [`usa23402`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23402) 미국 관심종목 거래량 갱신 종목 응답
    Usa23402Response,
    result_list,
    UsVolumeUpdate
);

optional_request! {
    /// [`usa24210`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24210) 미국 주식·업종 잔량률 급증 종목 요청
    Usa24210Request {
        stex_tp,
        inds_cd,
        rt_tp,
        stk_tp,
        tm,
        stk_cnd,
        trde_qty_tp,
        pric_cnd,
        trde_prica_cnd,
    }
}

impl Usa24210Request {
    /// 전송 전에 선택값과 `tm`의 정수 범위 검사
    ///
    /// # Errors
    ///
    /// 선택 코드가 허용 목록에 없거나 지정한 `tm`이 30 이하의 ASCII 숫자열이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.rt_tp, &["0", "1"])?;
        choice(&self.stk_tp, &["0", "1"])?;
        integer_limit(self.tm.as_deref(), 30)?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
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
        Ok(())
    }
}

fields! {
    /// 미국 시장의 잔량률 급증 종목 응답 행
    ///
    /// * [`usa24210`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24210) 미국 주식·업종 잔량률 급증 종목
    /// * [`usa24211`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24211) 미국 ETF 잔량률 급증 종목
    UsBookRatioSurge {
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        int,
        now_rt,
        sdnin_rt,
        tot_sel_req,
        tot_buy_req,
    }
}

collection!(
    /// [`usa24210`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24210) 미국 주식·업종 잔량률 급증 종목 응답
    Usa24210Response,
    result_list,
    UsBookRatioSurge
);

optional_request! {
    /// [`usa24211`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24211) 미국 ETF 잔량률 급증 종목 요청
    Usa24211Request {
        stex_tp,
        rt_tp,
        etf_cat1,
        etf_cat2,
        tm,
        stk_cnd,
        trde_qty_tp,
        pric_cnd,
        trde_prica_cnd,
    }
}

impl Usa24211Request {
    /// 전송 전에 선택값과 `tm`의 정수 범위 검사
    ///
    /// # Errors
    ///
    /// 선택 코드가 허용 목록에 없거나 지정한 `tm`이 30 이하의 ASCII 숫자열이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.rt_tp, &["0", "1"])?;
        integer_limit(self.tm.as_deref(), 30)?;
        choice(&self.stk_cnd, &["0", "1", "2"])?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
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
        Ok(())
    }
}

collection!(
    /// [`usa24211`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24211) 미국 ETF 잔량률 급증 종목 응답
    Usa24211Response,
    result_list,
    UsBookRatioSurge
);

optional_request! {
    /// [`usa24220`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24220) 미국 주식·업종 매물대 집중 종목 요청
    Usa24220Request {
        stex_tp,
        inds_cd,
        stk_tp,
        dt,
        prps_cnctr_rt,
        cond,
        prpscnt,
        trde_qty_tp,
        pric_cnd,
        trde_prica_cnd,
    }
}

impl Usa24220Request {
    /// 전송 전에 선택값과 `dt`·`prps_cnctr_rt`·`prpscnt`의 범위 검사
    ///
    /// # Errors
    ///
    /// - 선택 코드가 허용 목록에 없거나 지정한 `dt`와 `prpscnt`가 각각 300 이하, 99 이하의 ASCII
    ///   숫자열이 아니면 거부
    /// - 지정한 `prps_cnctr_rt`를 정확한 십진수로 읽을 수 없거나 0~100 범위를 벗어나도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        choice(&self.stk_tp, &["0", "1"])?;
        integer_limit(self.dt.as_deref(), 300)?;
        decimal_limit(&self.prps_cnctr_rt, "100")?;
        choice(&self.cond, &["0", "1", "2", "3"])?;
        integer_limit(self.prpscnt.as_deref(), 99)?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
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
        Ok(())
    }
}

fields! {
    /// 미국 시장의 매물대 집중 종목 응답 행
    ///
    /// * [`usa24220`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24220) 미국 주식·업종 매물대 집중 종목
    /// * [`usa24221`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24221) 미국 ETF 매물대 집중 종목
    UsConcentratedSupply {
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
        pric_cnd_st,
        pric_cnd_ed,
        prps_qty,
        prps_rt,
    }
}

collection!(
    /// [`usa24220`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24220) 미국 주식·업종 매물대 집중 종목 응답
    Usa24220Response,
    result_list,
    UsConcentratedSupply
);

optional_request! {
    /// [`usa24221`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24221) 미국 ETF 매물대 집중 종목 요청
    Usa24221Request {
        stex_tp,
        etf_cat1,
        etf_cat2,
        dt,
        prps_cnctr_rt,
        cond,
        prpscnt,
        trde_qty_tp,
        pric_cnd,
        trde_prica_cnd,
    }
}

impl Usa24221Request {
    /// 전송 전에 선택값과 `dt`·`prps_cnctr_rt`·`prpscnt`의 범위 검사
    ///
    /// # Errors
    ///
    /// - 선택 코드가 허용 목록에 없거나 지정한 `dt`와 `prpscnt`가 각각 300 이하, 99 이하의 ASCII
    ///   숫자열이 아니면 거부
    /// - 지정한 `prps_cnctr_rt`를 정확한 십진수로 읽을 수 없거나 0~100 범위를 벗어나도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.stex_tp, &["0", "1", "2", "3"])?;
        integer_limit(self.dt.as_deref(), 300)?;
        decimal_limit(&self.prps_cnctr_rt, "100")?;
        choice(&self.cond, &["0", "1", "2", "3"])?;
        integer_limit(self.prpscnt.as_deref(), 99)?;
        choice(
            &self.trde_qty_tp,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
        )?;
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
        Ok(())
    }
}

collection!(
    /// [`usa24221`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa24221) 미국 ETF 매물대 집중 종목 응답
    Usa24221Response,
    result_list,
    UsConcentratedSupply
);
