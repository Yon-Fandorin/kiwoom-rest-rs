//! 미국주식 월별 계절 수익률 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{ClientError, common::UsExchange, market::validation::nonempty};

fn year(v: &Option<String>) -> Result<(), ClientError> {
    if let Some(s) = v
        && (s.len() != 4 || !s.bytes().all(|b| b.is_ascii_digit()) || s == "0000")
    {
        return Err(ClientError::InvalidRequest("year must be YYYY"));
    }
    Ok(())
}

optional_request! {
    /// [`usa26411`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26411) 미국 주식 업종별 종목의 연간 등락률 요청
    Usa26411Request {
        inds_cd,
        srch_yr,
    }
}

impl Usa26411Request {
    /// 전송 전에 입력한 연도가 0000 이외의 네 자리 숫자인지 검사
    ///
    /// # Errors
    ///
    /// 지정한 연도가 ASCII 숫자 4자리가 아니거나 `0000`이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        year(&self.srch_yr)?;
        Ok(())
    }
}

fields! {
    /// 미국 업종·ETF 분류별 종목 등락률 응답 행
    ///
    /// * [`usa26411`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26411) 미국 주식 업종별 종목의 연간 등락률
    /// * [`usa26412`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26412) 미국 ETF 분류별 종목의 연간 등락률
    UsSeasonalStock {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        m01_prft_rt,
        m02_prft_rt,
        m03_prft_rt,
        m04_prft_rt,
        m05_prft_rt,
        m06_prft_rt,
        m07_prft_rt,
        m08_prft_rt,
        m09_prft_rt,
        m10_prft_rt,
        m11_prft_rt,
        m12_prft_rt,
    }
}

collection!(
    /// [`usa26411`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26411) 미국 주식 업종별 종목의 연간 등락률 응답
    Usa26411Response,
    result_list,
    UsSeasonalStock
);

optional_request! {
    /// [`usa26412`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26412) 미국 ETF 분류별 종목의 연간 등락률 요청
    Usa26412Request {
        etf_cat1,
        etf_cat2,
        srch_yr,
    }
}

impl Usa26412Request {
    /// 전송 전에 입력한 연도가 0000 이외의 네 자리 숫자인지 검사
    ///
    /// # Errors
    ///
    /// 지정한 연도가 ASCII 숫자 4자리가 아니거나 `0000`이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        year(&self.srch_yr)?;
        Ok(())
    }
}

collection!(
    /// [`usa26412`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26412) 미국 ETF 분류별 종목의 연간 등락률 응답
    Usa26412Response,
    result_list,
    UsSeasonalStock
);

optional_request! {
    /// [`usa26413`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26413) 미국 주식 업종별 연간 등락률 요청
    Usa26413Request {
        inds_cd,
    }
}

impl Usa26413Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

fields! {
    /// 미국 종목·업종·ETF의 연간 등락률 응답 행
    /// 연도 필드 `dt`의 `0`은 평균을 나타낼 수 있어 문자열로 보존
    ///
    /// * [`usa26413`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26413) 미국 주식 업종별 연간 등락률
    /// * [`usa26414`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26414) 미국 ETF 연간 등락률
    /// * [`usa26410`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26410) 미국 주식 종목별 연간 등락률
    UsSeasonalYear {
        dt,
        m01_prft_rt,
        m02_prft_rt,
        m03_prft_rt,
        m04_prft_rt,
        m05_prft_rt,
        m06_prft_rt,
        m07_prft_rt,
        m08_prft_rt,
        m09_prft_rt,
        m10_prft_rt,
        m11_prft_rt,
        m12_prft_rt,
    }
}

collection!(
    /// [`usa26413`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26413) 미국 주식 업종별 연간 등락률 응답
    Usa26413Response,
    result_list,
    UsSeasonalYear
);

optional_request! {
    /// [`usa26414`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26414) 미국 ETF 연간 등락률 요청
    Usa26414Request {
        etf_cat1,
        etf_cat2,
    }
}

impl Usa26414Request {
    /// 전송 전 요청 검증
    ///
    /// # Errors
    ///
    /// 추가로 검사할 조건이 없어 항상 성공
    pub fn validate(&self) -> Result<(), ClientError> {
        Ok(())
    }
}

collection!(
    /// [`usa26414`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26414) 미국 ETF 연간 등락률 응답
    Usa26414Response,
    result_list,
    UsSeasonalYear
);

us_quote_request!(
    /// [`usa26410`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26410) 미국 주식 종목별 연간 등락률 요청
    Usa26410Request
);

collection!(
    /// [`usa26410`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa26410) 미국 주식 종목별 연간 등락률 응답
    Usa26410Response,
    result_list,
    UsSeasonalYear
);
