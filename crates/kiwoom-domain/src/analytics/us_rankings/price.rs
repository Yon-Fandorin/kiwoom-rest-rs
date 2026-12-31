//! 미국주식 전일·특정일·최고가·최저가 대비 등락, 연속 등락과 주간거래 괴리율 순위 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    analytics::validation::{field_guard, guard, validate_relations},
};

/// 미국 관심종목 순위 요청 예제 세 개에 쓰이는 중첩 입력
///
/// 표에 하위 필드의 길이와 선택 코드가 명시되지 않아 빈 문자열이나 공백뿐인 값만 거부
///
/// * [`usa20512`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20512) 미국 관심종목
///   기간별 등락률 순위
/// * [`usa20922`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20922) 미국 관심종목 시가
///   대비 등락률 순위
/// * [`usa24162`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24162) 미국 관심종목 연속
///   상승·하락 순위
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct WatchlistSymbol {
    pub stex_tp: String,
    pub stk_cd: String,
}

impl WatchlistSymbol {
    /// 거래소, 종목 순으로 검사해 빈 문자열이나 공백뿐인 값은 거부
    ///
    /// # Errors
    ///
    /// 거래소나 종목코드가 비었거나 공백뿐이면 거부
    pub fn validate(&self) -> Result<(), ClientError> {
        guard(&self.stex_tp, usize::MAX, &[], false)?;
        guard(&self.stk_cd, usize::MAX, &[], false)
    }
}

endpoint!(
    /// [`usa20510`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20510) 미국 주식·업종 기간별 등락률 순위
    Usa20510Request,
    Usa20510Response,
    Usa20510Row,
    "usa20510",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        tm: (usize::MAX, &["1", "5", "10", "30"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        stdt_base_pric,
        endt_base_pric,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        stdt_trde_qty,
        endt_trde_qty
    }
);

endpoint!(
    /// [`usa20511`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20511) 미국 ETF 기간별 등락률 순위
    Usa20511Request,
    Usa20511Response,
    Usa20511Row,
    "usa20511",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `etf_cat1`·`etf_cat2`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        tm: (usize::MAX, &["1", "5", "10", "30"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        stdt_base_pric,
        endt_base_pric,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        stdt_trde_qty,
        endt_trde_qty
    }
);

endpoint!(
    /// [`usa20512`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20512) 미국 관심종목 기간별 등락률 순위
    Usa20512Request,
    Usa20512Response,
    Usa20512Row,
    "usa20512",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 관심종목의 거래소나 종목코드가 비었거나 공백뿐이면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        tm: (usize::MAX, &["1", "5", "10", "30"], false),
        trde_qty_tp: (usize::MAX, &["0", "10", "15", "20", "30", "50", "100", "300", "500"], false),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (usize::MAX, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], false),
        trde_prica_cnd: (
            usize::MAX,
            &["0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"],
            false
        ),
    },
    arrays {
        stk_cd: WatchlistSymbol,
    }
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        stdt_base_pric,
        endt_base_pric,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        stdt_trde_qty,
        endt_trde_qty,
    }
);

endpoint!(
    /// [`usa20910`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20910) 미국 주식·업종 전일 대비 등락률 순위
    Usa20910Request,
    Usa20910Response,
    Usa20910Row,
    "usa20910",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        inds_cls_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        sort_tp: (usize::MAX, &["1", "2", "3", "4", "5"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        sel_req,
        buy_req,
        trde_qty,
        cnt
    }
);

endpoint!(
    /// [`usa20911`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20911) 미국 ETF 전일 대비 등락률 순위
    Usa20911Request,
    Usa20911Response,
    Usa20911Row,
    "usa20911",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `etf_cat1`·`etf_cat2`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        sort_tp: (usize::MAX, &["1", "2", "3", "4", "5"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        sel_req,
        buy_req,
        trde_qty,
        cnt
    }
);

endpoint!(
    /// [`usa20920`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20920) 미국 주식·업종 시가 대비 등락률 순위
    Usa20920Request,
    Usa20920Response,
    Usa20920Row,
    "usa20920",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        sort_tp: (usize::MAX, &["1", "2"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        high_pric,
        low_pric,
        open_pric_pre,
        acc_trde_qty,
        cntr_tm,
        open_pric
    }
);

endpoint!(
    /// [`usa20921`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20921) 미국 ETF 시가 대비 등락률 순위
    Usa20921Request,
    Usa20921Response,
    Usa20921Row,
    "usa20921",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `etf_cat1`·`etf_cat2`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        sort_tp: (usize::MAX, &["1", "2"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        high_pric,
        low_pric,
        open_pric_pre,
        acc_trde_qty,
        cntr_tm,
        open_pric
    }
);

endpoint!(
    /// [`usa20922`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20922) 미국 관심종목 시가 대비 등락률 순위
    Usa20922Request,
    Usa20922Response,
    Usa20922Row,
    "usa20922",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 관심종목의 거래소나 종목코드가 비었거나 공백뿐이면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        sort_tp: (usize::MAX, &["1", "2"], false),
        stk_tp: (usize::MAX, &["0", "1", "2"], false),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (usize::MAX, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], false),
        trde_prica_cnd: (
            usize::MAX,
            &["0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"],
            false
        ),
        trde_qty_tp: (usize::MAX, &["0", "10", "15", "20", "30", "50", "100", "300", "500"], false),
    },
    arrays {
        stk_cd: WatchlistSymbol,
    }
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        high_pric,
        low_pric,
        open_pric_pre,
        acc_trde_qty,
        cntr_tm,
        open_pric,
    }
);

endpoint!(
    /// [`usa20940`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20940) 미국 주식·업종 누적 등락률 순위
    Usa20940Request,
    Usa20940Response,
    Usa20940Row,
    "usa20940",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`·`pric_cnd1`·`pric_cnd2`에 빈 값이나 공백만 입력하면 거부
    /// - `base_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        sort_tp: (usize::MAX, &["0", "1", "3", "4"], false),
        pric_cnd1: (usize::MAX, &[], false),
        pric_cnd2: (usize::MAX, &[], false),
        base_dt: (usize::MAX, &[], true)
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        hgst_pric,
        stk_high_dt,
        lwst_pric,
        stk_low_dt,
        acc_flu_rt,
        acc_flu_amt
    }
);

endpoint!(
    /// [`usa20941`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20941) 미국 ETF 누적 등락률 순위
    Usa20941Request,
    Usa20941Response,
    Usa20941Row,
    "usa20941",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 코드 이외의 검색 조건에 빈 값이나 공백만 입력하면 거부
    /// - `base_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        sort_tp: (usize::MAX, &["0", "1", "3", "4"], false),
        pric_cnd1: (usize::MAX, &[], false),
        pric_cnd2: (usize::MAX, &[], false),
        base_dt: (usize::MAX, &[], true)
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        hgst_pric,
        stk_high_dt,
        lwst_pric,
        stk_low_dt,
        acc_flu_rt,
        acc_flu_amt
    }
);

endpoint!(
    /// [`usa24110`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24110) 미국 주식·업종 최고가·최저가 대비 등락
    Usa24110Request,
    Usa24110Response,
    Usa24110Row,
    "usa24110",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_tp: (usize::MAX, &["0", "10", "15", "20", "30", "50", "100", "300", "500"], false),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (usize::MAX, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], false),
        trde_prica_cnd: (
            usize::MAX,
            &["0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"],
            false
        ),
        sort_tp: (usize::MAX, &["0", "1"], false),
        dt_tp: (usize::MAX, &["0", "1"], false),
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        oyr_hgst,
        oyr_lwst,
        week52_hgst_pric => "52wk_hgst_pric",
        week52_lwst_pric => "52wk_lwst_pric",
        hl_pre_sig,
        hl_pre,
        pre_flu_rt,
        base_dt,
        acc_trde_qty,
    }
);

endpoint!(
    /// [`usa24111`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24111) 미국 ETF 최고가·최저가 대비 등락
    Usa24111Request,
    Usa24111Response,
    Usa24111Row,
    "usa24111",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `etf_cat1`·`etf_cat2`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        trde_qty_tp: (usize::MAX, &["0", "10", "15", "20", "30", "50", "100", "300", "500"], false),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (usize::MAX, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], false),
        trde_prica_cnd: (
            usize::MAX,
            &["0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"],
            false
        ),
        sort_tp: (usize::MAX, &["0", "1"], false),
        dt_tp: (usize::MAX, &["0", "1"], false),
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        oyr_hgst,
        oyr_lwst,
        week52_hgst_pric => "52wk_hgst_pric",
        week52_lwst_pric => "52wk_lwst_pric",
        hl_pre_sig,
        hl_pre,
        pre_flu_rt,
        base_dt,
        acc_trde_qty,
    }
);

endpoint!(
    /// [`usa24120`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24120) 미국 주식·업종 지정일 등락
    Usa24120Request,
    Usa24120Response,
    Usa24120Row,
    "usa24120",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`에 빈 값이나 공백만 입력하면 거부
    /// - `base_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        base_dt: (usize::MAX, &[], true),
        sort_tp: (usize::MAX, &["0", "2"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        base_dt,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        acc_trde_qty,
        trde_prica,
        open_pric,
        high_pric,
        low_pric,
        flu_rt
    }
);

endpoint!(
    /// [`usa24121`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24121) 미국 ETF 지정일 등락
    Usa24121Request,
    Usa24121Response,
    Usa24121Row,
    "usa24121",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `etf_cat1`·`etf_cat2`에 빈 값이나 공백만 입력하면 거부
    /// - `base_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        base_dt: (usize::MAX, &[], true),
        sort_tp: (usize::MAX, &["0", "2"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        base_dt,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        acc_trde_qty,
        trde_prica,
        open_pric,
        high_pric,
        low_pric,
        flu_rt
    }
);

endpoint!(
    /// [`usa24160`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24160) 미국 주식·업종 연속 상승·하락 순위
    Usa24160Request,
    Usa24160Response,
    Usa24160Row,
    "usa24160",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        sort_tp: (usize::MAX, &["0", "1", "2", "3", "4", "5"], false)
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        base_close_pric,
        base_pre_rt,
        conti_dt
    }
);

endpoint!(
    /// [`usa24161`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24161) 미국 ETF 연속 상승·하락 순위
    Usa24161Request,
    Usa24161Response,
    Usa24161Row,
    "usa24161",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `etf_cat1`·`etf_cat2`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        sort_tp: (usize::MAX, &["0", "1", "2", "3", "4", "5"], false)
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        base_close_pric,
        base_pre_rt,
        conti_dt
    }
);

endpoint!(
    /// [`usa24162`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24162) 미국 관심종목 연속 상승·하락 순위
    Usa24162Request,
    Usa24162Response,
    Usa24162Row,
    "usa24162",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 관심종목의 거래소나 종목코드가 비었거나 공백뿐이면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        trde_qty_tp: (usize::MAX, &["0", "10", "15", "20", "30", "50", "100", "300", "500"], false),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (usize::MAX, &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"], false),
        trde_prica_cnd: (
            usize::MAX,
            &["0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"],
            false
        ),
        sort_tp: (usize::MAX, &["0", "1", "2", "3", "4", "5"], false),
    },
    arrays {
        stk_cd: WatchlistSymbol,
    }
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        base_close_pric,
        base_pre_rt,
        conti_dt,
    }
);

endpoint!(
    /// [`usa24290`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24290) 미국 주식·업종 주간 거래 괴리율 순위
    Usa24290Request,
    Usa24290Response,
    Usa24290Row,
    "usa24290",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        inds_cls_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        sort_tp: (usize::MAX, &["0", "1", "2", "3", "4"], false)
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        reg_close_pric,
        reg_pre_sig,
        reg_pre,
        dispty_rt,
        cntr_tm,
        cntr_str,
        cnt
    }
);

endpoint!(
    /// [`usa24291`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24291) 미국 ETF 주간 거래 괴리율 순위
    Usa24291Request,
    Usa24291Response,
    Usa24291Row,
    "usa24291",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `etf_cat1`·`etf_cat2`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "15", "20", "30", "50", "100", "300", "500"],
            false
        ),
        stk_cnd: (usize::MAX, &["0", "1", "2"], false),
        pric_cnd: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10"],
            false
        ),
        trde_prica_cnd: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        sort_tp: (usize::MAX, &["0", "1", "2", "3", "4"], false)
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        reg_close_pric,
        reg_pre_sig,
        reg_pre,
        dispty_rt,
        cntr_tm,
        cntr_str,
        cnt,
        sel_bid,
        buy_bid,
        sel_req,
        buy_req
    }
);
