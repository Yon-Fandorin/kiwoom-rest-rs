//! 국내 종목 정보·목록, 업종·회원사 목록과 메모 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ClientError, market::validation::bounded, symbols::validate_stock_code};

stock_request!(
    /// [`ka10001`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10001) 주식 기본 정보 요청
    Ka10001Request,
    20
);

// 숫자처럼 보이는 응답 값도 원본 문자열로 유지
fields! {
    /// [`ka10001`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10001) 주식 기본 정보 응답
    Ka10001Response {
        stk_cd,
        stk_nm,
        setl_mm,
        fav,
        cap,
        flo_stk,
        crd_rt,
        oyr_hgst,
        oyr_lwst,
        mac,
        mac_wght,
        for_exh_rt,
        repl_pric,
        per,
        eps,
        roe,
        pbr,
        ev,
        bps,
        sale_amt,
        bus_pro,
        cup_nga,
        h250 => "250hgst",
        l250 => "250lwst",
        high_pric,
        open_pric,
        low_pric,
        upl_pric,
        lst_pric,
        base_pric,
        exp_cntr_pric,
        exp_cntr_qty,
        h250_dt => "250hgst_pric_dt",
        h250_pre_rt => "250hgst_pric_pre_rt",
        l250_dt => "250lwst_pric_dt",
        l250_pre_rt => "250lwst_pric_pre_rt",
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        trde_pre,
        fav_unit,
        dstr_stk,
        dstr_rt,
    }
}

/// [`ka10100`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10100) 개별 종목 정보 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10100Request {
    pub stk_cd: String,
}

impl Ka10100Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 공백뿐이거나 문자 수가 6이 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        validate_stock_code(&self.stk_cd)
    }
}

fields! {
    /// [`ka10100`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10100) 개별 종목 정보 응답
    Ka10100Response {
        code,
        name,
        list_count => "listCount",
        audit_info => "auditInfo",
        reg_day => "regDay",
        last_price => "lastPrice",
        state,
        market_code => "marketCode",
        market_name => "marketName",
        up_name => "upName",
        up_size_name => "upSizeName",
        company_class_name => "companyClassName",
        order_warning => "orderWarning",
        nxt_enable => "nxtEnable",
    }
}

// 목록 조회의 선택값과 공개 가이드의 문자열은 일대일로 대응
wire_enum! {
    /// 국내 종목 목록에 포함할 시장 구분
    StockListMarket {
        Kospi => "0",
        Kosdaq => "10",
        Kotc => "30",
        Konex => "50",
        Etn => "60",
        LimitedLossEtn => "70",
        Gold => "80",
        VolatilityEtn => "90",
        Infrastructure => "2",
        Elw => "3",
        MutualFund => "4",
        SubscriptionRights => "5",
        Reit => "6",
        SubscriptionCertificate => "7",
        Etf => "8",
        HighYieldFund => "9",
    }
}

/// [`ka10099`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10099) 종목 정보 목록 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10099Request {
    pub mrkt_tp: StockListMarket,
}

fields! {
    /// [`ka10099`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10099) 종목 정보 목록 응답 행
    DomesticStock {
        code,
        name,
        list_count => "listCount",
        audit_info => "auditInfo",
        reg_day => "regDay",
        last_price => "lastPrice",
        state,
        market_code => "marketCode",
        market_name => "marketName",
        up_name => "upName",
        up_size_name => "upSizeName",
        company_class_name => "companyClassName",
        order_warning => "orderWarning",
        nxt_enable => "nxtEnable",
    }
}

collection!(
    /// [`ka10099`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10099) 종목 정보 목록 응답
    Ka10099Response,
    list,
    DomesticStock
);

/// [`ka10102`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10102) 회원사 목록 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ka10102Request {}

fields! {
    /// [`ka10102`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10102) 회원사 목록 응답 행
    DomesticMember {
        code,
        name,
        gb,
    }
}

collection!(
    /// [`ka10102`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10102) 회원사 목록 응답
    Ka10102Response,
    list,
    DomesticMember
);

/// [`ka10103`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10103) 종목 메모 조회 요청의 종목 입력 행
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DomesticMemoInput {
    /// `stk_cd` 선택 입력
    ///
    /// 값을 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

/// [`ka10103`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10103) 종목 메모 조회 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ka10103Request {
    /// `input_list` 선택 입력
    ///
    /// 값을 생략하면 요청에서 제외
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_list: Option<Vec<DomesticMemoInput>>,
}

impl Ka10103Request {
    /// 전송 전에 문서에 명시된 요청 제약 검사
    ///
    /// # Errors
    ///
    /// 입력 행에 지정한 종목코드가 비었거나 공백뿐이거나 12자를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        for row in self.input_list.iter().flatten() {
            if let Some(code) = &row.stk_cd {
                bounded(code, 12)?;
            }
        }
        Ok(())
    }
}

fields! {
    /// [`ka10103`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10103) 종목 메모 조회 응답 행
    DomesticMemo {
        stk_cd,
        memo,
    }
}

/// [`ka10103`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10103) 종목 메모 조회 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Ka10103Response {
    /// `rtcd` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcd: Option<String>,

    /// `result_list` 원본 응답 값
    ///
    /// 필드 생략 시 `None`으로 보존
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<DomesticMemo>>,

    /// 타입에 선언되지 않은 브로커 응답 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

wire_enum! {
    /// 국내 업종 코드 목록을 조회할 시장 구분
    DomesticIndustryMarket {
        Kospi => "0",
        Kosdaq => "1",
        Kospi200 => "2",
        Kospi100 => "4",
        Krx100 => "7",
    }
}

/// [`ka10101`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10101) 업종 코드 목록 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka10101Request {
    pub mrkt_tp: DomesticIndustryMarket,
}

fields! {
    /// [`ka10101`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10101) 업종 코드 목록 응답 행
    /// `marketCode`의 표기 유형은 `List<Map>`이나 설명과 예시에 따라 문자열로 해석
    DomesticIndustry {
        market_code => "marketCode",
        code,
        name,
        group,
    }
}

collection!(
    /// [`ka10101`](https://openapi.kiwoom.com/guide/apiGuideContents/01/ka10101) 업종 코드 목록 응답
    Ka10101Response,
    list,
    DomesticIndustry
);
