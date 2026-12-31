//! 종목 뉴스 목록과 본문 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ClientError, dates::BrokerDate, market::validation::choice};

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/20/ka07020 (확인일: 2026-12-29)
/// [`ka07020`](https://openapi.kiwoom.com/guide/apiGuideContents/20/ka07020) 뉴스 목록 요청
///
/// 모든 조건을 생략할 수 있는 뉴스 목록 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ka07020Request {
    /// 조회할 뉴스 일자
    #[serde(skip_serializing_if = "Option::is_none")]
    pub ssil: Option<BrokerDate>,

    /// 언론사 구분
    ///
    /// 문서에 허용 값 목록 없음
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nwgbcd: Option<String>,

    /// 검색 대상
    ///
    /// 1은 제목, 2는 내용, 3은 제목과 내용
    #[serde(skip_serializing_if = "Option::is_none")]
    pub jbbsgb: Option<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}

impl Ka07020Request {
    /// 뉴스 목록의 선택 조건 검사
    ///
    /// # Errors
    ///
    /// 지정한 `jbbsgb`가 `1`, `2`, `3` 중 하나가 아니거나
    /// `nwgbcd` 또는 `stk_cd`를 빈 문자열이나 공백만으로 지정하면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.jbbsgb, &["1", "2", "3"])?;
        for v in [&self.nwgbcd, &self.stk_cd].into_iter().flatten() {
            nonblank(v)?;
        }
        Ok(())
    }
}

fields! {
    /// [`ka07020`](https://openapi.kiwoom.com/guide/apiGuideContents/20/ka07020) 뉴스 목록 응답 행
    DomesticNews {
        ssil,
        ctim,
        nwck,
        nwgbcd,
        ngbcd,
        stk_cd,
        nwobj,
        nwissr,
        nwissgb,
        hnam,
        nwadgb,
    }
}

collection!(
    /// [`ka07020`](https://openapi.kiwoom.com/guide/apiGuideContents/20/ka07020) 뉴스 목록 응답
    Ka07020Response,
    result_list,
    DomesticNews
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/20/ka07021 (확인일: 2026-12-29)
/// [`ka07021`](https://openapi.kiwoom.com/guide/apiGuideContents/20/ka07021) 뉴스 상세 정보 요청
///
/// 목록 조회 결과의 식별값으로 지정하는 뉴스 본문 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka07021Request {
    /// `Y`는 상세 조회, 생략은 본문만 조회
    #[serde(skip_serializing_if = "Option::is_none")]
    pub dsgb: Option<String>,

    pub ssil: BrokerDate,

    pub nwck: String,

    pub nwgbcd: String,

    pub ngbcd: String,
}

impl Ka07021Request {
    /// 뉴스 본문 조회 구분과 식별값 검사
    ///
    /// # Errors
    ///
    /// 지정한 `dsgb`가 `Y`가 아니거나 `nwck`, `nwgbcd`, `ngbcd` 중 하나라도
    /// 빈 문자열이거나 공백만 있으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        choice(&self.dsgb, &["Y"])?;
        nonblank(&self.nwck)?;
        nonblank(&self.nwgbcd)?;
        nonblank(&self.ngbcd)
    }
}

fields! {
    /// [`ka07021`](https://openapi.kiwoom.com/guide/apiGuideContents/20/ka07021) 뉴스 상세 정보 응답
    Ka07021Response {
        nwbdy,
        ssil,
        ctim,
        nwck,
        nwgbcd,
        ngbcd,
        stk_cd,
        hnam,
        nwobj,
        nwissr,
        nwissgb,
        nwadgb,
    }
}

fn nonblank(value: &str) -> Result<(), ClientError> {
    if value.trim().is_empty() {
        return Err(ClientError::InvalidRequest("empty news filter"));
    }
    Ok(())
}
