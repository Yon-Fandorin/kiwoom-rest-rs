//! 미국주식 가격·거래량 조건 조회의 공통 관심종목 입력

use serde::{Deserialize, Serialize};

use crate::common::UsExchange;

/// 미국 조건 조회에 전달하는 종목·거래소 입력 행
///
/// * [`usa20932`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20932) 미국 관심종목 가격
///   급등락
/// * [`usa20972`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa20972) 미국 관심종목
///   고가·저가 근접 종목
/// * [`usa23402`](https://openapi.kiwoom.com/guide/apiGuideContents/31/usa23402) 미국 관심종목
///   거래량 갱신 종목
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct UsWatchItem {
    /// 생략하면 요청에서 제외하는 선택 입력 `stex_tp`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stex_tp: Option<UsExchange>,

    /// 생략하면 요청에서 제외하는 선택 입력 `stk_cd`
    #[serde(skip_serializing_if = "Option::is_none")]
    pub stk_cd: Option<String>,
}
