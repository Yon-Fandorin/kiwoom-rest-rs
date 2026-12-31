//! 테마 그룹과 구성 종목 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{code, digits, required, stock};
use crate::ClientError;

time_range!(1, 99, INVALID_DAYS => "days outside documented ");

fn days(value: &str) -> Result<(), ClientError> {
    digits(value, 2)?;
    if !matches!(value.parse::<u8>(), Ok(MIN_TIME..=MAX_TIME)) {
        return Err(ClientError::InvalidRequest(INVALID_DAYS));
    }
    Ok(())
}

/// [`ka90001`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka90001) 테마 그룹별 조회 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka90001Request {
    pub qry_tp: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
    pub date_tp: String,
    /// 가이드에서 삭제 예정으로 표시한 검색 조건
    #[serde(skip_serializing_if = "Option::is_none")]
    pub thema_nm: Option<String>,
    pub flu_pl_amt_tp: String,
    pub stex_tp: String,
}

impl Ka90001Request {
    /// 테마 검색 조건과 종목코드의 조합 검사
    ///
    /// # Errors
    ///
    /// - 조회·등락·거래소 코드가 허용 목록에 없거나 일수가 ASCII 숫자 한두 자리로 나타낸 1~99가
    ///   아니면 거부
    /// - 종목 검색에서 종목코드가 빠지거나 지정한 코드가 ASCII 영숫자 6자가 아니거나 테마명이
    ///   50자를 넘으면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        code(&self.qry_tp, &["0", "2"])?;
        days(&self.date_tp)?;
        code(&self.flu_pl_amt_tp, &["1", "2", "3", "4"])?;
        code(&self.stex_tp, &["1", "2", "3"])?;
        if let Some(s) = &self.stk_cd {
            stock(s)?;
        }
        if self.qry_tp == "2" && self.stk_cd.is_none() {
            return Err(ClientError::InvalidRequest(
                "stock search requires stock code",
            ));
        }
        if self
            .thema_nm
            .as_ref()
            .is_some_and(|s| s.chars().count() > 50)
        {
            return Err(ClientError::InvalidRequest(
                "theme exceeds documented length",
            ));
        }
        Ok(())
    }
}

fields!(
    /// [`ka90001`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka90001) 테마 그룹별 조회 응답 행
    Ka90001Row {
        thema_grp_cd,
        thema_nm,
        stk_num,
        flu_sig,
        flu_rt,
        rising_stk_num,
        fall_stk_num,
        dt_prft_rt,
        main_stk
    }
);

response!(
    /// [`ka90001`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka90001) 테마 그룹별 조회 응답
    Ka90001Response {} thema_grp:Ka90001Row
);

/// [`ka90002`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka90002) 테마 구성 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka90002Request {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_tp: Option<String>,
    pub thema_grp_cd: String,
    pub stex_tp: String,
}

impl Ka90002Request {
    /// 테마 그룹 코드와 거래소, 조회 일수 검사
    ///
    /// # Errors
    ///
    /// - 테마 그룹 코드가 ASCII 숫자 1~6자리가 아니거나 거래소 구분이 1·2·3 이외의 값이면 거부
    /// - 지정한 일수가 ASCII 숫자 한두 자리로 나타낸 1~99가 아니어도 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(v) = &self.date_tp {
            days(v)?;
        }
        digits(&self.thema_grp_cd, 6)?;
        code(&self.stex_tp, &["1", "2", "3"])?;
        Ok(())
    }
}

fields!(
    /// [`ka90002`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka90002) 테마 구성 종목 응답 행
    Ka90002Row {
        stk_cd,
        stk_nm,
        cur_prc,
        flu_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        sel_bid,
        sel_req,
        buy_bid,
        buy_req,
        dt_prft_rt_n
    }
);

response!(
    /// [`ka90002`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka90002) 테마 구성 종목 응답
    Ka90002Response {flu_rt,dt_prft_rt} thema_comp_stk:Ka90002Row
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/11/ka06550 (확인일: 2026-12-29)
/// [`ka06550`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka06550) 인포스탁 섹터별 구성 종목 요청
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Ka06550Request {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub date_tp: Option<String>,
    pub thema_grp_cd: String,
    pub stex_tp: String,
}

impl Ka06550Request {
    /// 테마 그룹 코드, 거래소 구분과 선택 일수 검사
    ///
    /// # Errors
    ///
    /// - 테마 그룹 코드가 ASCII 숫자 1~6자리가 아니거나 거래소 구분이 1·2·3 이외의 값이면 거부
    /// - 지정한 일수가 ASCII 숫자 한두 자리로 나타낸 1~99가 아니면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        if let Some(v) = &self.date_tp {
            days(v)?;
        }
        digits(&self.thema_grp_cd, 6)?;
        code(&self.stex_tp, &["1", "2", "3"])
    }
}

fields!(
    /// [`ka06550`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka06550) 인포스탁 섹터별 구성 종목 응답 행
    Ka06550Row {
        stk_cd,
        stk_nm,
        cur_prc,
        flu_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        trde_prica,
        sel_bid,
        sel_req,
        buy_bid,
        buy_req,
        dt_prft_rt_n,
        mac
    }
);

response!(
    /// [`ka06550`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka06550) 인포스탁 섹터별 구성 종목 응답
    Ka06550Response {flu_rt,dt_prft_rt} result_list:Ka06550Row
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/11/ka10106 (확인일: 2026-12-29)
/// [`ka10106`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka10106) 인포스탁 테마 코드 목록 요청
///
/// 입력이 없는 테마 목록 조회 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ka10106Request {}

impl Ka10106Request {
    /// 테마 목록 조회 요청 검사
    ///
    /// # Errors
    ///
    /// 검사할 입력 필드가 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

fields!(
    /// [`ka10106`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka10106) 인포스탁 테마 코드 목록 응답 행
    Ka10106Row { code, name }
);

response!(
    /// [`ka10106`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka10106) 인포스탁 테마 코드 목록 응답
    Ka10106Response {} list:Ka10106Row
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/11/ka10107 (확인일: 2026-12-29)
/// [`ka10107`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka10107) 인포스탁 테마별 종목 목록 요청
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Ka10107Request {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub code: Option<String>,
}

impl Ka10107Request {
    /// 선택한 테마 코드 검사
    ///
    /// # Errors
    ///
    /// 코드를 생략하면 허용하고 빈 문자열이나 공백뿐인 코드는 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        // 길이와 형식은 문서에 없어 공백 여부만 확인
        if let Some(v) = &self.code {
            required(v, usize::MAX)?;
        }
        Ok(())
    }
}

fields!(
    /// [`ka10107`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka10107) 인포스탁 테마별 종목 목록 응답 행
    Ka10107Row { stk_cd }
);

response!(
    /// [`ka10107`](https://openapi.kiwoom.com/guide/apiGuideContents/11/ka10107) 인포스탁 테마별 종목 목록 응답
    Ka10107Response {} list:Ka10107Row
);
