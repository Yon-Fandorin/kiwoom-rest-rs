//! 금현물 시세 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::required_choice;
use crate::{ClientError, dates::BrokerDate, symbols::GOLD_SYMBOLS};

required_request! {
    /// [`ka50010`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50010) 금현물 체결 추이 요청
    Ka50010Request {
        stk_cd: String,
    }
}

impl Ka50010Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 `M04020000`이나 `M04020100`이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.stk_cd, GOLD_SYMBOLS)
    }
}

fields! {
    /// [`ka50010`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50010) 금현물 체결 추이 응답 행
    DomesticGoldExecution {
        cntr_pric,
        pred_pre,
        flu_rt,
        trde_qty,
        acc_trde_prica,
        cntr_trde_qty,
        tm,
        pre_sig,
        pri_sel_bid_unit,
        pri_buy_bid_unit,
        trde_pre,
        trde_tern_rt,
        cntr_str,
    }
}

collection!(
    /// [`ka50010`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50010) 금현물 체결 추이 응답
    Ka50010Response,
    gold_cntr,
    DomesticGoldExecution
);

required_request! {
    /// [`ka50012`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50012) 금현물 일별 추이 요청
    Ka50012Request {
        stk_cd: String,
        base_dt: BrokerDate,
    }
}

impl Ka50012Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 `M04020000`이나 `M04020100`이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.stk_cd, GOLD_SYMBOLS)
    }
}

fields! {
    /// [`ka50012`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50012) 금현물 일별 추이 응답 행
    DomesticGoldDaily {
        cur_prc,
        pred_pre,
        flu_rt,
        trde_qty,
        acc_trde_prica,
        open_pric,
        high_pric,
        low_pric,
        dt,
        pre_sig,
        orgn_netprps,
        for_netprps,
        ind_netprps,
    }
}

collection!(
    /// [`ka50012`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50012) 금현물 일별 추이 응답
    Ka50012Response,
    gold_daly_trnsn,
    DomesticGoldDaily
);

required_request! {
    /// [`ka50087`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50087) 금현물 예상 체결 요청
    Ka50087Request {
        stk_cd: String,
    }
}

impl Ka50087Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 `M04020000`이나 `M04020100`이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.stk_cd, GOLD_SYMBOLS)
    }
}

fields! {
    /// [`ka50087`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50087) 금현물 예상 체결 응답 행
    DomesticGoldExpected {
        exp_cntr_pric,
        exp_pred_pre,
        exp_flu_rt,
        exp_acc_trde_qty,
        exp_cntr_trde_qty,
        exp_tm,
        exp_pre_sig,
        stex_tp,
    }
}

collection!(
    /// [`ka50087`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50087) 금현물 예상 체결 응답
    Ka50087Response,
    gold_expt_exec,
    DomesticGoldExpected
);

required_request! {
    /// [`ka50100`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50100) 금현물 시세 요청
    Ka50100Request {
        stk_cd: String,
    }
}

impl Ka50100Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 `M04020000`이나 `M04020100`이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.stk_cd, GOLD_SYMBOLS)
    }
}

fields! {
    /// [`ka50100`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50100) 금현물 시세 응답
    Ka50100Response {
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        open_pric,
        high_pric,
        low_pric,
        pred_rt,
        upl_pric,
        lst_pric,
        pred_close_pric,
    }
}

required_request! {
    /// [`ka50101`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50101) 금현물 호가 요청
    Ka50101Request {
        stk_cd: String,
        tic_scope: String,
    }
}

impl Ka50101Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 `M04020000`·`M04020100` 이외의 값이거나 `tic_scope`가 1·3·5·10·30 이외의 값이면
    /// 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.stk_cd, GOLD_SYMBOLS)?;
        required_choice(&self.tic_scope, &["1", "3", "5", "10", "30"])?;
        Ok(())
    }
}

fields! {
    /// [`ka50101`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50101) 금현물 호가 응답 행
    DomesticGoldBook {
        cntr_pric,
        pred_pre,
        flu_rt,
        trde_qty,
        acc_trde_prica,
        cntr_trde_qty,
        tm,
        pre_sig,
        pri_sel_bid_unit,
        pri_buy_bid_unit,
        trde_pre,
        trde_tern_rt,
        cntr_str,
        lpmmcm_nm_1,
        stex_tp,
    }
}

collection!(
    /// [`ka50101`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka50101) 금현물 호가 응답
    Ka50101Response,
    gold_bid,
    DomesticGoldBook
);
