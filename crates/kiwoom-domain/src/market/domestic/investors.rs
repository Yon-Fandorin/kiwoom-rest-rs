//! 국내 투자자·기관·회원사 매매 동향 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::required_choice;
use crate::{
    ClientError,
    dates::{BrokerDate, validate_dates},
    market::validation::bounded,
};

required_request! {
    /// [`ka10044`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10044) 기관의 일별 매매 종목 요청
    Ka10044Request {
        strt_dt: BrokerDate,
        end_dt: BrokerDate,
        trde_tp: String,
        mrkt_tp: String,
        stex_tp: String,
    }
}

impl Ka10044Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 거래·시장·거래소 등 요청의 구분 코드가 허용 목록에 없거나 시작일이 종료일보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.trde_tp, &["1", "2"])?;
        required_choice(&self.mrkt_tp, &["001", "101"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        validate_dates(&self.strt_dt, &self.end_dt)?;
        Ok(())
    }
}

fields! {
    /// [`ka10044`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10044) 기관의 일별 매매 종목 응답 행
    DomesticInstitutionalStock {
        stk_cd,
        stk_nm,
        netprps_qty,
        netprps_amt,
    }
}

collection!(
    /// [`ka10044`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10044) 기관의 일별 매매 종목 응답
    Ka10044Response,
    daly_orgn_trde_stk,
    DomesticInstitutionalStock
);

required_request! {
    /// [`ka10045`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10045) 종목별 기관 매매 추이 요청
    Ka10045Request {
        stk_cd: String,
        strt_dt: BrokerDate,
        end_dt: BrokerDate,
        orgn_prsm_unp_tp: String,
        for_prsm_unp_tp: String,
    }
}

impl Ka10045Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 종목코드가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - 기관·외국인 추정 단가 구분이 1·2 이외의 값이거나 시작일이 종료일보다 늦어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        required_choice(&self.orgn_prsm_unp_tp, &["1", "2"])?;
        required_choice(&self.for_prsm_unp_tp, &["1", "2"])?;
        validate_dates(&self.strt_dt, &self.end_dt)?;
        Ok(())
    }
}

fields! {
    /// [`ka10045`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10045) 종목별 기관 매매 추이 응답 행
    DomesticInstitutionalTrend {
        dt,
        close_pric,
        pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        orgn_dt_acc,
        orgn_daly_nettrde_qty,
        for_dt_acc,
        for_daly_nettrde_qty,
        limit_exh_rt,
    }
}

/// [`ka10045`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10045) 종목별 기관 매매 추이 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10045Response {
    /// `orgn_prsm_avg_pric` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub orgn_prsm_avg_pric: Option<String>,

    /// `for_prsm_avg_pric` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub for_prsm_avg_pric: Option<String>,

    /// `stk_orgn_trde_trnsn` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_orgn_trde_trnsn: Option<Vec<DomesticInstitutionalTrend>>,

    /// 타입에 선언되지 않은 브로커 응답 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

required_request! {
    /// [`ka10078`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10078) 증권사별 종목 매매 동향 요청
    Ka10078Request {
        mmcm_cd: String,
        stk_cd: String,
        strt_dt: BrokerDate,
        end_dt: BrokerDate,
    }
}

impl Ka10078Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 회원사 코드나 종목코드가 비었거나 공백뿐이거나 각각 3자·20자를 넘으면 거부
    /// - 시작일이 종료일보다 늦어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        member_code(&self.mmcm_cd)?;
        bounded(&self.stk_cd, 20)?;
        validate_dates(&self.strt_dt, &self.end_dt)?;
        Ok(())
    }
}

fn member_code(code: &str) -> Result<(), ClientError> {
    if code.trim().is_empty() {
        return Err(ClientError::InvalidRequest("empty member code"));
    }
    if code.chars().count() > 3 {
        return Err(ClientError::InvalidRequest(
            "member code exceeds documented length",
        ));
    }

    Ok(())
}

fields! {
    /// [`ka10078`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10078) 증권사별 종목 매매 동향 응답 행
    DomesticMemberStockTrend {
        dt,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        netprps_qty,
        buy_qty,
        sell_qty,
    }
}

collection!(
    /// [`ka10078`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10078) 증권사별 종목 매매 동향 응답
    Ka10078Response,
    sec_stk_trde_trend,
    DomesticMemberStockTrend
);

required_request! {
    /// [`ka10063`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10063) 투자자별 장중 매매 요청
    Ka10063Request {
        mrkt_tp: String,
        amt_qty_tp: String,
        invsr: String,
        frgn_all: String,
        smtm_netprps_tp: String,
        stex_tp: String,
    }
}

impl Ka10063Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `mrkt_tp`·`amt_qty_tp`·`invsr`·`frgn_all`·`smtm_netprps_tp`·`stex_tp` 중 허용 목록에 없는
    /// 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_choice(&self.amt_qty_tp, &["1"])?;
        required_choice(&self.invsr, &["0", "1", "2", "3", "4", "5", "6", "7"])?;
        required_choice(&self.frgn_all, &["0", "1"])?;
        required_choice(&self.smtm_netprps_tp, &["0", "1"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10063`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10063) 투자자별 장중 매매 응답 행
    DomesticIntradayInvestor {
        stk_cd,
        stk_nm,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        netprps_amt,
        prev_netprps_amt,
        buy_amt,
        netprps_amt_irds,
        buy_amt_irds,
        sell_amt,
        sell_amt_irds,
        netprps_qty,
        prev_pot_netprps_qty,
        netprps_irds,
        buy_qty,
        buy_qty_irds,
        sell_qty,
        sell_qty_irds,
    }
}

collection!(
    /// [`ka10063`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10063) 투자자별 장중 매매 응답
    Ka10063Response,
    opmr_invsr_trde,
    DomesticIntradayInvestor
);

required_request! {
    /// [`ka10066`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10066) 투자자별 장 마감 후 매매 요청
    Ka10066Request {
        mrkt_tp: String,
        amt_qty_tp: String,
        trde_tp: String,
        stex_tp: String,
    }
}

impl Ka10066Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// `mrkt_tp`·`amt_qty_tp`·`trde_tp`·`stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.mrkt_tp, &["000", "001", "101"])?;
        required_choice(&self.amt_qty_tp, &["1", "2"])?;
        required_choice(&self.trde_tp, &["0", "1", "2"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10066`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10066) 투자자별 장 마감 후 매매 응답 행
    DomesticInvestorAfterClose {
        stk_cd,
        stk_nm,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        ind_invsr,
        frgnr_invsr,
        orgn,
        fnnc_invt,
        insrnc,
        invtrt,
        etc_fnnc,
        bank,
        penfnd_etc,
        samo_fund,
        natn,
        etc_corp,
    }
}

collection!(
    /// [`ka10066`](https://openapi.kiwoom.com/guide/apiGuideContents/02/ka10066) 투자자별 장 마감 후 매매 응답
    Ka10066Response,
    opaf_invsr_trde,
    DomesticInvestorAfterClose
);

/// [`ka10043`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10043) 거래원 매물대 분석 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10043Request {
    pub stk_cd: String,

    pub strt_dt: BrokerDate,

    pub end_dt: BrokerDate,

    pub qry_dt_tp: String,

    pub pot_tp: String,

    pub dt: String,

    pub sort_base: String,

    pub mmcm_cd: String,

    pub stex_tp: String,
}

impl Ka10043Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 회원사 코드나 종목코드가 비었거나 공백뿐이거나 각각 3자·20자를 넘으면 거부
    /// - 조회·기간·정렬·거래소 등 구분 코드가 허용 목록에 없거나 시작일이 종료일보다 늦어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        required_choice(&self.qry_dt_tp, &["0", "1"])?;
        required_choice(&self.pot_tp, &["0", "1"])?;
        required_choice(&self.dt, &["5", "10", "20", "40", "60", "120"])?;
        required_choice(&self.sort_base, &["1", "2"])?;
        member_code(&self.mmcm_cd)?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        validate_dates(&self.strt_dt, &self.end_dt)?;
        Ok(())
    }
}

fields! {
    /// [`ka10043`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10043) 거래원 매물대 분석 응답 행
    DomesticMemberSupply {
        dt,
        close_pric,
        pre_sig,
        pred_pre,
        sel_qty,
        buy_qty,
        netprps_qty,
        trde_qty_sum,
        trde_wght,
    }
}

collection!(
    /// [`ka10043`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10043) 거래원 매물대 분석 응답
    Ka10043Response,
    trde_ori_prps_anly,
    DomesticMemberSupply
);

/// [`ka10052`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10052) 거래원 순간 거래량 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10052Request {
    pub mmcm_cd: String,

    pub mrkt_tp: String,

    pub qty_tp: String,

    pub pric_tp: String,

    pub stex_tp: String,

    /// `stk_cd` 선택 입력
    ///
    /// 값을 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Ka10052Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 회원사 코드가 비었거나 공백뿐이거나 3자를 넘거나 시장·수량·가격·거래소 코드가 허용 목록에
    ///   없으면 거부
    /// - 지정한 종목코드가 비었거나 공백뿐이거나 20자를 넘어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        member_code(&self.mmcm_cd)?;
        required_choice(&self.mrkt_tp, &["0", "1", "2", "3"])?;
        required_choice(
            &self.qty_tp,
            &["0", "1", "2", "3", "5", "10", "30", "50", "100"],
        )?;
        required_choice(&self.pric_tp, &["0", "1", "2", "3", "4", "5", "8"])?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        if let Some(s) = &self.stk_cd {
            bounded(s, 20)?;
        }
        Ok(())
    }
}

fields! {
    /// [`ka10052`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10052) 거래원 순간 거래량 응답 행
    DomesticMemberMoment {
        tm,
        stk_cd,
        stk_nm,
        trde_ori_nm,
        tp,
        mont_trde_qty,
        acc_netprps,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
    }
}

collection!(
    /// [`ka10052`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10052) 거래원 순간 거래량 응답
    Ka10052Response,
    trde_ori_mont_trde_qty,
    DomesticMemberMoment
);

/// [`ka10058`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10058) 투자자별 일일 매매 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10058Request {
    pub strt_dt: BrokerDate,

    pub end_dt: BrokerDate,

    pub trde_tp: String,

    pub mrkt_tp: String,

    pub invsr_tp: String,

    pub stex_tp: String,
}

impl Ka10058Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 거래·시장·거래소 등 요청의 구분 코드가 허용 목록에 없거나 시작일이 종료일보다 늦으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        required_choice(&self.trde_tp, &["1", "2"])?;
        required_choice(&self.mrkt_tp, &["001", "101"])?;
        required_choice(
            &self.invsr_tp,
            &[
                "8000", "9000", "1000", "3000", "3100", "5000", "4000", "2000", "6000", "7000",
                "7100", "9999",
            ],
        )?;
        required_choice(&self.stex_tp, &["1", "2", "3"])?;
        validate_dates(&self.strt_dt, &self.end_dt)?;
        Ok(())
    }
}

fields! {
    /// [`ka10058`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10058) 투자자별 일일 매매 종목 응답 행
    DomesticInvestorDailyStock {
        stk_cd,
        stk_nm,
        netslmt_qty,
        netslmt_amt,
        prsm_avg_pric,
        cur_prc,
        pre_sig,
        pred_pre,
        avg_pric_pre,
        pre_rt,
        dt_trde_qty,
    }
}

collection!(
    /// [`ka10058`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10058) 투자자별 일일 매매 종목 응답
    Ka10058Response,
    invsr_daly_trde_stk,
    DomesticInvestorDailyStock
);

/// [`ka10059`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10059) 종목별 투자자·기관 매매 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10059Request {
    pub dt: BrokerDate,

    pub stk_cd: String,

    pub amt_qty_tp: String,

    pub trde_tp: String,

    pub unit_tp: String,
}

impl Ka10059Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이거나 20자를 넘거나 금액·수량, 거래, 단위 구분이 허용 목록에
    /// 없으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        required_choice(&self.amt_qty_tp, &["1", "2"])?;
        required_choice(&self.trde_tp, &["0", "1", "2"])?;
        required_choice(&self.unit_tp, &["1000", "1"])?;
        Ok(())
    }
}

fields! {
    /// [`ka10059`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10059) 종목별 투자자·기관 매매 응답 행
    DomesticInvestorStock {
        dt,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        acc_trde_prica,
        ind_invsr,
        frgnr_invsr,
        orgn,
        fnnc_invt,
        insrnc,
        invtrt,
        etc_fnnc,
        bank,
        penfnd_etc,
        samo_fund,
        natn,
        etc_corp,
        natfor,
    }
}

collection!(
    /// [`ka10059`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10059) 종목별 투자자·기관 매매 응답
    Ka10059Response,
    stk_invsr_orgn,
    DomesticInvestorStock
);

/// [`ka10061`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10061) 종목별 투자자·기관 매매 합계 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10061Request {
    pub stk_cd: String,

    pub strt_dt: BrokerDate,

    pub end_dt: BrokerDate,

    pub amt_qty_tp: String,

    pub trde_tp: String,

    pub unit_tp: String,
}

impl Ka10061Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// - 종목코드가 비었거나 공백뿐이거나 20자를 넘거나 금액·수량, 거래, 단위 구분이 허용 목록에
    ///   없으면 거부
    /// - 시작일이 종료일보다 늦어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        bounded(&self.stk_cd, 20)?;
        required_choice(&self.amt_qty_tp, &["1", "2"])?;
        required_choice(&self.trde_tp, &["0"])?;
        required_choice(&self.unit_tp, &["1000", "1"])?;
        validate_dates(&self.strt_dt, &self.end_dt)?;
        Ok(())
    }
}

fields! {
    /// [`ka10061`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10061) 종목별 투자자·기관 매매 합계 응답 행
    DomesticInvestorTotals {
        ind_invsr,
        frgnr_invsr,
        orgn,
        fnnc_invt,
        insrnc,
        invtrt,
        etc_fnnc,
        bank,
        penfnd_etc,
        samo_fund,
        natn,
        etc_corp,
        natfor,
    }
}

collection!(
    /// [`ka10061`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10061) 종목별 투자자·기관 매매 합계 응답
    Ka10061Response,
    stk_invsr_orgn_tot,
    DomesticInvestorTotals
);
