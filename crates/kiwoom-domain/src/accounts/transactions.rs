//! 계좌 거래 이력의 선택값·요청·응답과 타입별 계약 검증
//! 문자열의 부호·패딩·빈 값과 응답·행의 알 수 없는 필드 보존
//! 필드의 존재만으로 총액·순액·세금 또는 과거 환율의 의미를 확정하지 않음
//! 선택값이 누락되거나 빈 문자열이어도 수치 0으로 바꾸지 않음

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    common::{DomesticExchange, ProductType, SortOrder, UsExchange, YesNo},
    dates::{BrokerDate, validate_dates},
};

macro_rules! row {
    ($(#[$doc:meta])+ $name:ident {$($field:ident),+ $(,)?}) => {
        $(#[$doc])+
        #[derive(Debug, Clone, Serialize, Deserialize, Default)]
        #[non_exhaustive]
        pub struct $name {
            $(
                #[serde(default, skip_serializing_if = "Option::is_none")]
                pub $field: Option<String>,
            )+
            /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
            #[serde(flatten)]
            pub extra: BTreeMap<String, serde_json::Value>
        }
    }
}

wire_enum!(
    /// 국내 위탁 계좌에서 조회할 거래 종류
    DomesticTransactionType {
        All => "0",
        DepositsWithdrawals => "1",
        SecuritiesTransfers => "2",
        Trades => "3",
        Buys => "4",
        Sells => "5",
        Deposits => "6",
        Withdrawals => "7",
        CollateralLoanDeposit => "A",
        SellCollateralLoanDeposit => "B",
        CashRepayment => "C",
        Fx => "F",
        DepositsWithdrawalsAndFx => "M",
        ForeignCurrencyBuy => "G",
        ForeignCurrencySell => "H",
        FxSettlementDeposit => "I",
        FxSettlementWithdrawal => "J"
    }
);

/// [`kt00015`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00015) 위탁 계좌 종합 거래 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Kt00015Request {
    pub strt_dt: BrokerDate,
    pub end_dt: BrokerDate,
    pub tp: DomesticTransactionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crnc_cd: Option<String>,
    pub gds_tp: ProductType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub frgn_stex_code: Option<String>,
    pub dmst_stex_tp: DomesticExchange,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub qry_sort_tp: Option<SortOrder>,
}

impl Kt00015Request {
    /// 조회 기간과 종목·통화·거래소 코드의 바이트 길이 검사
    ///
    /// # Errors
    ///
    /// - 시작일이 종료일보다 늦거나 종목코드가 12바이트, 해외 거래소 코드가 10바이트를 넘으면 거부
    /// - 지정한 통화 코드가 정확히 3바이트가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        validate_dates(&self.strt_dt, &self.end_dt)?;
        let too_long = ClientError::InvalidRequest("field exceeds documented length");
        if self.stk_cd.as_ref().is_some_and(|s| s.len() > 12) {
            return Err(too_long);
        }
        if self.crnc_cd.as_ref().is_some_and(|s| s.len() != 3) {
            return Err(ClientError::InvalidRequest(
                "crnc_cd must be exactly 3 bytes",
            ));
        }
        if self.frgn_stex_code.as_ref().is_some_and(|s| s.len() > 10) {
            return Err(too_long);
        }
        Ok(())
    }
}

row!(
    /// [`kt00015`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00015) 위탁 계좌 종합 거래 내역 응답 행
    DomesticTransaction {
        trde_dt,
        trde_no,
        rmrk_nm,
        crd_deal_tp_nm,
        exct_amt,
        loan_amt_rpya,
        fc_trde_amt,
        fc_exct_amt,
        entra_remn,
        crnc_cd,
        trde_ocr_tp,
        trde_kind_nm,
        stk_nm,
        trde_amt,
        trde_agri_tax,
        rpy_diffa,
        fc_trde_tax,
        dly_sum,
        fc_entra,
        mdia_tp_nm,
        io_tp,
        io_tp_nm,
        orig_deal_no,
        stk_cd,
        trde_qty_jwa_cnt,
        cmsn,
        int_ls_usfe,
        fc_cmsn,
        fc_dly_sum,
        vlbl_nowrm,
        proc_tm,
        isin_cd,
        stex_cd,
        stex_nm,
        trde_unit,
        incm_resi_tax,
        loan_dt,
        uncl_ocr,
        rpym_sum,
        cntr_dt,
        rcpy_no,
        prcsr,
        proc_brch,
        trde_stle,
        txon_base_pric,
        tax_sum_cmsn,
        frgn_pay_txam,
        fc_uncl_ocr,
        rpym_sum_fr,
        rcpmnyer,
        trde_prtc_tp
    }
);

/// [`kt00015`](https://openapi.kiwoom.com/guide/apiGuideContents/08/kt00015) 위탁 계좌 종합 거래 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Kt00015Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub trst_ovrl_trde_prps_array: Option<Vec<DomesticTransaction>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

wire_enum!(
    /// 미국 주식 계좌에서 조회할 매매 범위
    /// `ust21100` 표에 없는 `tp=8`은 제외하며 서버의 `8` 허용 여부와 전체 조회의 배당 포함 여부는 미확인
    UsTransactionType {
        All => "0",
        Trades => "3",
        Buys => "4",
        Sells => "5"
    }
);

/// [`ust21100`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21100) 미국 주식 거래 내역 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ust21100Request {
    pub strt_dt: BrokerDate,
    pub end_dt: BrokerDate,
    pub tp: UsTransactionType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<UsExchange>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    pub krw_repl_skip_yn: YesNo,
}

impl Ust21100Request {
    /// 조회 기간과 종목코드의 바이트 길이 검사
    ///
    /// # Errors
    ///
    /// 시작일이 종료일보다 늦거나 지정한 종목코드가 12바이트를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        validate_dates(&self.strt_dt, &self.end_dt)?;
        if self.stk_cd.as_ref().is_some_and(|s| s.len() > 12) {
            return Err(ClientError::InvalidRequest(
                "ticker exceeds documented length",
            ));
        }
        Ok(())
    }
}

row!(
    /// [`ust21100`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21100) 미국 주식 거래 내역 응답 행
    UsTransaction {
        deal_dt,
        deal_kind_nm,
        rmrk_nm,
        deal_amt,
        tax_tot_amt,
        exct_amt,
        uncl_ocr,
        fc_uncl_ocr,
        entra_remn,
        deal_no,
        stk_nm,
        deal_qty,
        fc_deal_tax,
        frgn_pay_txam,
        rpym_sum,
        fc_rpym_sum,
        fc_entra,
        mdia_nm,
        orig_deal_no,
        stk_cd,
        uv_exrt,
        fc_cmsn,
        fc_exct_amt,
        dly_sum,
        fc_dly_sum,
        vlbl_nowrm,
        stex_nm,
        fc_deal_amt,
        proc_time,
        crnc_code
    }
);

/// [`ust21100`](https://openapi.kiwoom.com/guide/apiGuideContents/32/ust21100) 미국 주식 거래 내역 응답
///
/// 문자열의 부호·패딩·빈 값을 원본 그대로 보존
/// 생략된 목록은 `None`으로 보존해 빈 배열과 구분
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ust21100Response {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub acnt_print: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sell_sum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buy_sum: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<UsTransaction>>,

    /// 이 타입에 선언되지 않은 필드의 원래 이름과 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}
