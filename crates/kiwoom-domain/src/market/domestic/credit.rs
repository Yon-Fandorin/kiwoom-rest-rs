//! 국내 신용 매매 동향과 신용 가능 종목 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::required_choice;
use crate::{
    ClientError,
    dates::BrokerDate,
    market::validation::{bounded, choice},
};

required_request! {
    /// [`ka10013`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10013) 신용 매매 동향 요청
    Ka10013Request {
        stk_cd: String,
        dt: BrokerDate,
        qry_tp: String,
    }
}

impl Ka10013Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이거나 20자를 넘거나 `qry_tp`가 1·2 이외의 값이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        required_choice(&self.qry_tp, &["1", "2"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10013`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10013) 신용 매매 동향 응답 행
    DomesticCreditTrend {
        dt,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        trde_qty,
        new,
        rpya,
        remn,
        amt,
        pre,
        shr_rt,
        remn_rt,
    }
}

collection!(
    /// [`ka10013`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10013) 신용 매매 동향 응답
    Ka10013Response,
    crd_trde_trend,
    DomesticCreditTrend
);

/// [`kt20016`](https://openapi.kiwoom.com/guide/apiGuideContents/01/kt20016) 신용융자 가능 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt20016Request {
    pub mrkt_deal_tp: String,

    /// `crd_stk_grde_tp` 선택 입력
    ///
    /// 값을 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crd_stk_grde_tp: Option<String>,

    /// `stk_cd` 선택 입력
    ///
    /// 값을 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Kt20016Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 시장·신용 등급 코드가 허용 목록에 없거나 지정한 종목코드가 비었거나 공백뿐이거나 12자를
    /// 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_deal_tp, &["%", "1", "0"])?;
        choice(&self.crd_stk_grde_tp, &["%", "A", "B", "C", "D", "E"])?;
        if let Some(c) = &self.stk_cd {
            bounded(c, 12)?;
        }
        Ok(())
    }
}

fields! {
    /// [`kt20016`](https://openapi.kiwoom.com/guide/apiGuideContents/01/kt20016) 신용융자 가능 종목 응답 행
    DomesticCreditAvailable {
        stk_cd,
        stk_nm,
        crd_assr_rt,
        repl_pric,
        pred_close_pric,
        crd_limit_over_yn,
        crd_limit_over_txt,
    }
}

/// [`kt20016`](https://openapi.kiwoom.com/guide/apiGuideContents/01/kt20016) 신용융자 가능 종목 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt20016Response {
    /// `crd_loan_able` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crd_loan_able: Option<String>,

    /// `crd_loan_pos_stk` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crd_loan_pos_stk: Option<Vec<DomesticCreditAvailable>>,

    /// 타입에 선언되지 않은 브로커 응답 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

required_request! {
    /// [`kt20017`](https://openapi.kiwoom.com/guide/apiGuideContents/01/kt20017) 신용융자 가능 여부 요청
    Kt20017Request {
        stk_cd: String,
    }
}

impl Kt20017Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이거나 12자를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 12)?;
        Ok(())
    }
}

fields! {
    /// [`kt20017`](https://openapi.kiwoom.com/guide/apiGuideContents/01/kt20017) 신용융자 가능 여부 응답
    Kt20017Response {
        crd_alow_yn,
    }
}
