//! 미국 종목·업종·지수·ETF 목록과 메모 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    common::UsExchange,
    market::validation::{bounded, nonempty},
};

/// [`usa10098`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10098) 미국 주식 거래소 구분 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa10098Request {
    pub stk_cd: String,
}

impl Usa10098Request {
    /// 전송 전에 종목코드가 비었거나 공백뿐인지 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        nonempty(&self.stk_cd)
    }
}

fields! {
    /// 미국 주식 종목 정보 응답 행
    ///
    /// * [`usa10098`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10098) 미국 주식 거래소 구분
    /// * [`usa10099`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10099) 미국 주식 종목 목록
    UsStock {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        mkgb,
        upgb,
        is_etf => "isEtf",
    }
}

collection!(
    /// [`usa10098`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10098) 미국 주식 거래소 구분 응답
    Usa10098Response,
    list,
    UsStock
);

wire_enum! {
    /// 미국 종목 목록에 포함할 거래소 범위
    UsExchangeFilter {
        All => "%",
        Amex => "NA",
        Nasdaq => "ND",
        Nyse => "NY",
    }
}

/// [`usa10099`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10099) 미국 주식 종목 목록 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa10099Request {
    pub stex_tp: UsExchangeFilter,
}

collection!(
    /// [`usa10099`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10099) 미국 주식 종목 목록 응답
    Usa10099Response,
    list,
    UsStock
);

/// [`usa10100`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10100) 미국 주식 종목 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Usa10100Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `stex_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<UsExchange>,

    pub stk_cd: String,
}

impl Usa10100Request {
    /// 전송 전에 종목코드가 비었거나 공백뿐인지 검사
    ///
    /// # Errors
    ///
    /// 종목코드가 비었거나 공백뿐이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        nonempty(&self.stk_cd)
    }
}

fields! {
    /// [`usa10100`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10100) 미국 주식 종목 조회 응답
    Usa10100Response {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        mkgb,
        upgb,
        is_etf => "isEtf",
    }
}

wire_enum! {
    /// 미국 시장 조회에 적용할 지역 구분
    UsRegionFilter {
        All => "%",
        UnitedStates => "1",
    }
}

/// [`usa10101`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10101) 미국 주식 업종 목록 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa10101Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `gubun`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gubun: Option<UsRegionFilter>,
}

fields! {
    /// [`usa10101`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10101) 미국 주식 업종 목록 응답 행
    UsIndustry {
        inds_cd,
        inds_nm,
        inds_enm,
    }
}

collection!(
    /// [`usa10101`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10101) 미국 주식 업종 목록 응답
    Usa10101Response,
    list,
    UsIndustry
);

wire_enum! {
    /// 미국 지수 목록의 조회 범위
    UsIndexFilter {
        All => "%",
        Nasdaq => "NQ",
        Sp500 => "NS",
        Dow => "NW",
    }
}

/// [`usa10102`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10102) 미국 지수 목록 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa10102Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `index_qry_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub index_qry_tp: Option<UsIndexFilter>,
}

fields! {
    /// [`usa10102`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10102) 미국 지수 목록 응답 행
    UsIndex {
        index_cd,
        index_nm,
        index_enm,
    }
}

collection!(
    /// [`usa10102`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10102) 미국 지수 목록 응답
    Usa10102Response,
    list,
    UsIndex
);

/// [`usa10103`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10103) 미국 주식 종목 메모 요청의 종목 입력 행
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsMemoInput {
    /// 생략하면 요청에서 제외하는 선택 입력 `stex_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<UsExchange>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

/// [`usa10103`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10103) 미국 주식 종목 메모 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa10103Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `input_list`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub input_list: Option<Vec<UsMemoInput>>,
}

impl Usa10103Request {
    /// 전송 전에 각 행에 입력한 종목코드의 공백 여부와 길이(최대 18자) 검사
    ///
    /// # Errors
    ///
    /// 입력 행에 지정한 종목코드가 비었거나 공백뿐이거나 18자를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        for row in self.input_list.iter().flatten() {
            if let Some(code) = &row.stk_cd {
                bounded(code, 18)?;
            }
        }
        Ok(())
    }
}

fields! {
    /// [`usa10103`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10103) 미국 주식 종목 메모 응답 행
    UsMemo {
        stex_tp,
        stk_cd,
        memo,
    }
}

/// [`usa10103`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10103) 미국 주식 종목 메모 응답
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[non_exhaustive]
pub struct Usa10103Response {
    /// `rtcd` 원본 응답 문자열
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtcd: Option<String>,

    /// `result_list` 원본 응답 목록
    /// 생략 시 `None`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result_list: Option<Vec<UsMemo>>,

    /// 타입에 선언되지 않은 브로커 응답 필드
    #[serde(flatten)]
    pub extra: BTreeMap<String, serde_json::Value>,
}

/// [`usa10104`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10104) 미국 ETF·ETN 목록 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa10104Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `stex_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<UsExchangeFilter>,
}

fields! {
    /// [`usa10104`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10104) 미국 ETF·ETN 목록 응답 행
    UsEtf {
        stex_tp,
        code,
        cate1,
        cate2,
        etn,
        mkgb,
        upnm,
    }
}

collection!(
    /// [`usa10104`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10104) 미국 ETF·ETN 목록 응답
    Usa10104Response,
    list,
    UsEtf
);

wire_enum! {
    /// 미국 ETF 분류 목록의 조회 범위
    UsCategoryFilter {
        All => "%",
        First => "1",
        Second => "2",
    }
}

/// [`usa10105`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10105) 미국 ETF 분류 목록 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Usa10105Request {
    /// 생략하면 요청에서 제외하는 선택 입력 `gubun`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub gubun: Option<UsCategoryFilter>,
}

fields! {
    /// [`usa10105`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10105) 미국 ETF 분류 목록 응답 행
    UsEtfCategory {
        gubun,
        cate1,
        cate1nam,
        cate2,
        cate2nam,
    }
}

collection!(
    /// [`usa10105`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa10105) 미국 ETF 분류 목록 응답
    Usa10105Response,
    list,
    UsEtfCategory
);
