//! 국내 프로그램 매매 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{domestic_stock_with_suffix, required_choice};
use crate::{
    ClientError,
    dates::BrokerDate,
    market::validation::{bounded, choice},
};

required_request! {
    /// [`ka90003`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka90003) 프로그램 순매수 상위 50개 종목 요청
    Ka90003Request {
        trde_upper_tp: String,
        amt_qty_tp: String,
        mrkt_tp: String,
        stex_tp: String,
    }
}

impl Ka90003Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - `trde_upper_tp`나 `amt_qty_tp`가 `1`·`2` 이외의 값이면 거부
    /// - `mrkt_tp`가 `P00101`·`P10102` 이외의 값이면 거부
    /// - `stex_tp`가 `1`·`2`·`3` 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.trde_upper_tp, &["1", "2"])?;
        required_choice(&self.amt_qty_tp, &["1", "2"])?;
        required_choice(&self.mrkt_tp, &["P00101", "P10102"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka90003`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka90003) 프로그램 순매수 상위 50개 종목 응답 행
    DomesticProgramRank {
        rank,
        stk_cd,
        stk_nm,
        cur_prc,
        flu_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        prm_sell_amt,
        prm_buy_amt,
        prm_netprps_amt,
    }
}

collection!(
    /// [`ka90003`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka90003) 프로그램 순매수 상위 50개 종목 응답
    Ka90003Response,
    prm_netprps_upper_50,
    DomesticProgramRank
);

required_request! {
    /// [`ka90004`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka90004) 종목별 프로그램 매매 현황 요청
    Ka90004Request {
        dt: BrokerDate,
        mrkt_tp: String,
        stex_tp: String,
    }
}

impl Ka90004Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `mrkt_tp`·`stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["P00101", "P10102"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka90004`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka90004) 종목별 프로그램 매매 현황 응답 행
    DomesticProgramStock {
        stk_cd,
        stk_nm,
        cur_prc,
        flu_sig,
        pred_pre,
        buy_cntr_qty,
        buy_cntr_amt,
        sel_cntr_qty,
        sel_cntr_amt,
        netprps_prica,
        all_trde_rt,
    }
}

/// [`ka90004`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka90004) 종목별 프로그램 매매 현황 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka90004Response {
    /// `tot_1` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_1: Option<String>,

    /// `tot_2` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_2: Option<String>,

    /// `tot_3` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_3: Option<String>,

    /// `tot_4` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_4: Option<String>,

    /// `tot_5` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_5: Option<String>,

    /// `tot_6` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tot_6: Option<String>,

    /// `stk_prm_trde_prst` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_prm_trde_prst: Option<Vec<DomesticProgramStock>>,

    /// 타입에 선언되지 않은 브로커 응답 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

required_request! {
    /// [`ka90005`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90005) 시간대별 프로그램 매매 추이 요청
    Ka90005Request {
        date: BrokerDate,
        amt_qty_tp: String,
        mrkt_tp: String,
        min_tic_tp: String,
        stex_tp: String,
    }
}

impl Ka90005Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 거래소와 시장 코드의 조합이 허용 목록에 없거나 `amt_qty_tp`가 1·2, `min_tic_tp`가 0·1 이외의
    /// 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.amt_qty_tp, &["1", "2"])?;
        match self.stex_tp.as_str() {
            "1" => required_choice(&self.mrkt_tp, &["P00101", "P10102"])?,
            "2" => required_choice(&self.mrkt_tp, &["P001_NX01", "P101_NX02"])?,
            "3" => required_choice(&self.mrkt_tp, &["P001_AL01", "P101_AL02"])?,
            _ => return Err(ClientError::InvalidRequest("undocumented exchange")),
        }
        required_choice(&self.min_tic_tp, &["0", "1"])
    }
}

fields! {
    /// 시간대별·일자별 프로그램 매매 추이 응답 행
    /// `cntr_tm`은 `ka90005`에서 `HHmmss`이고 `ka90010`에서는 날짜도 포함
    ///
    /// * [`ka90005`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90005) 시간대별 프로그램 매매 추이
    /// * [`ka90010`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90010) 일자별 프로그램 매매 추이
    DomesticProgramTrend {
        cntr_tm,
        dfrt_trde_sel,
        dfrt_trde_buy,
        dfrt_trde_netprps,
        ndiffpro_trde_sel,
        ndiffpro_trde_buy,
        ndiffpro_trde_netprps,
        dfrt_trde_sell_qty,
        dfrt_trde_buy_qty,
        dfrt_trde_netprps_qty,
        ndiffpro_trde_sell_qty,
        ndiffpro_trde_buy_qty,
        ndiffpro_trde_netprps_qty,
        all_sel,
        all_buy,
        all_netprps,
        kospi200,
        basis,
    }
}

collection!(
    /// [`ka90005`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90005) 시간대별 프로그램 매매 추이 응답
    Ka90005Response,
    prm_trde_trnsn,
    DomesticProgramTrend
);

required_request! {
    /// [`ka90010`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90010) 일자별 프로그램 매매 추이 요청
    /// 거래소 `3`의 코스닥은 `ka90005`의 `P101_AL02`와 달리 표에 적힌 `P001_AL02` 사용
    Ka90010Request {
        date: BrokerDate,
        amt_qty_tp: String,
        mrkt_tp: String,
        min_tic_tp: String,
        stex_tp: String,
    }
}

impl Ka90010Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 거래소와 시장 코드의 조합이 허용 목록에 없거나 `amt_qty_tp`가 1·2, `min_tic_tp`가 0·1 이외의
    /// 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.amt_qty_tp, &["1", "2"])?;
        match self.stex_tp.as_str() {
            "1" => required_choice(&self.mrkt_tp, &["P00101", "P10102"])?,
            "2" => required_choice(&self.mrkt_tp, &["P001_NX01", "P101_NX02"])?,
            "3" => required_choice(&self.mrkt_tp, &["P001_AL01", "P001_AL02"])?,
            _ => return Err(ClientError::InvalidRequest("undocumented exchange")),
        }
        required_choice(&self.min_tic_tp, &["0", "1"])
    }
}

collection!(
    /// [`ka90010`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90010) 일자별 프로그램 매매 추이 응답
    Ka90010Response,
    prm_trde_trnsn,
    DomesticProgramTrend
);

required_request! {
    /// [`ka90006`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90006) 프로그램 차익거래 잔고 추이 요청
    Ka90006Request {
        date: BrokerDate,
        stex_tp: String,
    }
}

impl Ka90006Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka90006`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90006) 프로그램 차익거래 잔고 추이 응답 행
    DomesticProgramArbitrageBalance {
        dt,
        buy_dfrt_trde_qty,
        buy_dfrt_trde_amt,
        buy_dfrt_trde_irds_amt,
        sel_dfrt_trde_qty,
        sel_dfrt_trde_amt,
        sel_dfrt_trde_irds_amt,
    }
}

collection!(
    /// [`ka90006`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90006) 프로그램 차익거래 잔고 추이 응답
    Ka90006Response,
    prm_trde_dfrt_remn_trnsn,
    DomesticProgramArbitrageBalance
);

required_request! {
    /// [`ka90007`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90007) 프로그램 매매 누적 추이 요청
    /// 가이드의 조회 범위는 종료일 기준 1년이며 실제 제공 기간은 미확인
    Ka90007Request {
        date: BrokerDate,
        amt_qty_tp: String,
        mrkt_tp: String,
        stex_tp: String,
    }
}

impl Ka90007Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `amt_qty_tp`·`mrkt_tp`·`stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.amt_qty_tp, &["1", "2"])?;
        required_choice(&self.mrkt_tp, &["0", "1"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka90007`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90007) 프로그램 매매 누적 추이 응답 행
    DomesticProgramCumulative {
        dt,
        kospi200,
        basis,
        dfrt_trde_tdy,
        dfrt_trde_acc,
        ndiffpro_trde_tdy,
        ndiffpro_trde_acc,
        all_tdy,
        all_acc,
    }
}

collection!(
    /// [`ka90007`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90007) 프로그램 매매 누적 추이 응답
    Ka90007Response,
    prm_trde_acc_trnsn,
    DomesticProgramCumulative
);

/// [`ka90013`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90013) 종목별·일자별 프로그램 매매 추이 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka90013Request {
    pub stk_cd: String,

    /// `amt_qty_tp` 선택 입력
    ///
    /// 값을 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub amt_qty_tp: Option<String>,

    /// `date` 선택 입력
    ///
    /// 값을 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date: Option<BrokerDate>,
}

impl Ka90013Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이거나 20자를 넘거나 지정한 `amt_qty_tp`가 1·2 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        choice(&self.amt_qty_tp, &["1", "2"])?;
        Ok(())
    }
}

fields! {
    /// [`ka90013`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90013) 종목별·일자별 프로그램 매매 추이 응답 행
    DomesticProgramDailyStock {
        dt,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        prm_sell_amt,
        prm_buy_amt,
        prm_netprps_amt,
        prm_netprps_amt_irds,
        prm_sell_qty,
        prm_buy_qty,
        prm_netprps_qty,
        prm_netprps_qty_irds,
        base_pric_tm,
        dbrt_trde_rpy_sum,
        remn_rcvord_sum,
        stex_tp,
    }
}

collection!(
    /// [`ka90013`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90013) 종목별·일자별 프로그램 매매 추이 응답
    Ka90013Response,
    stk_daly_prm_trde_trnsn,
    DomesticProgramDailyStock
);

/// [`ka90008`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90008) 종목별·시간대별 프로그램 매매 추이 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka90008Request {
    pub amt_qty_tp: String,

    pub stk_cd: String,

    pub date: BrokerDate,
}

impl Ka90008Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 종목코드가 ASCII 숫자 6자리 또는 그 뒤에 `_NX`나 `_AL`을 붙인 형식이 아니면 거부
    /// - `amt_qty_tp`가 1이나 2가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.amt_qty_tp, &["1", "2"])?;
        domestic_stock_with_suffix(&self.stk_cd)
    }
}

fields! {
    /// [`ka90008`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90008) 종목별·시간대별 프로그램 매매 추이 응답 행
    DomesticProgramTimeStock {
        tm,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        prm_sell_amt,
        prm_buy_amt,
        prm_netprps_amt,
        prm_netprps_amt_irds,
        prm_sell_qty,
        prm_buy_qty,
        prm_netprps_qty,
        prm_netprps_qty_irds,
        base_pric_tm,
        dbrt_trde_rpy_sum,
        remn_rcvord_sum,
        stex_tp,
    }
}

collection!(
    /// [`ka90008`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka90008) 종목별·시간대별 프로그램 매매 추이 응답
    Ka90008Response,
    stk_tm_prm_trde_trnsn,
    DomesticProgramTimeStock
);
