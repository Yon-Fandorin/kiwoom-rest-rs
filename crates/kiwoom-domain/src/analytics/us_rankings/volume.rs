//! 미국주식 거래량·거래대금·시가총액·회전율 순위 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    analytics::validation::{field_guard, validate_relations},
};

endpoint!(
    /// [`usa20530`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20530) 미국 주식·업종 당일 거래량 순위
    Usa20530Request,
    Usa20530Response,
    Usa20530Row,
    "usa20530",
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
        qry_tp: (usize::MAX, &["0", "1", "2"], false)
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
        acc_trde_qty,
        pred_rt,
        trde_prica
    }
);

endpoint!(
    /// [`usa20531`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20531) 미국 ETF 당일 거래량 순위
    Usa20531Request,
    Usa20531Response,
    Usa20531Row,
    "usa20531",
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
        qry_tp: (usize::MAX, &["0", "1", "2"], false)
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
        acc_trde_qty,
        pred_rt,
        trde_prica
    }
);

endpoint!(
    /// [`usa20540`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20540) 미국 주식·업종 당일 거래대금 순위
    Usa20540Request,
    Usa20540Response,
    Usa20540Row,
    "usa20540",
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
        )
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
        acc_trde_qty,
        pred_trde_qty,
        trde_prica
    }
);

endpoint!(
    /// [`usa20541`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20541) 미국 ETF 당일 거래대금 순위
    Usa20541Request,
    Usa20541Response,
    Usa20541Row,
    "usa20541",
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
        )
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
        acc_trde_qty,
        pred_trde_qty,
        trde_prica
    }
);

endpoint!(
    /// [`usa20550`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20550) 미국 주식·업종 시가총액 순위
    Usa20550Request,
    Usa20550Response,
    Usa20550Row,
    "usa20550",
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
        )
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        mac,
        trde_pre_rt,
        mac_wght,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty
    }
);

endpoint!(
    /// [`usa20551`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20551) 미국 ETF 시가총액 순위
    Usa20551Request,
    Usa20551Response,
    Usa20551Row,
    "usa20551",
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
        )
    },
    scalars {},
    result_list {
        rank,
        mgn_type,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        mac,
        trde_pre_rt,
        mac_wght,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty
    }
);

endpoint!(
    /// [`usa20960`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20960) 미국 주식·업종 전일 거래 순위
    Usa20960Request,
    Usa20960Response,
    Usa20960Row,
    "usa20960",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `inds_cd`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        inds_cd: (usize::MAX, &[], false),
        stk_tp: (usize::MAX, &["0", "1"], false),
        qry_tp: (usize::MAX, &["0", "1"], false)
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
        pred_rt,
        acc_trde_qty
    }
);

endpoint!(
    /// [`usa20961`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20961) 미국 ETF 전일 거래 순위
    Usa20961Request,
    Usa20961Response,
    Usa20961Row,
    "usa20961",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `etf_cat1`·`etf_cat2`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stex_tp: (usize::MAX, &["0", "1", "2", "3"], false),
        etf_cat1: (usize::MAX, &[], false),
        etf_cat2: (usize::MAX, &[], false),
        qry_tp: (usize::MAX, &["0", "1"], false)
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
        pred_rt,
        acc_trde_qty
    }
);

endpoint!(
    /// [`usa24150`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24150) 미국 주식·업종 회전율 순위
    Usa24150Request,
    Usa24150Response,
    Usa24150Row,
    "usa24150",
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
        trde_tern_rt,
        day2_avg_tern_rt => "2d_avg_tern_rt",
        day10_avg_tern_rt => "10d_avg_tern_rt",
        day20_avg_tern_rt => "20d_avg_tern_rt",
    }
);

endpoint!(
    /// [`usa24151`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24151) 미국 ETF 회전율 순위
    Usa24151Request,
    Usa24151Response,
    Usa24151Row,
    "usa24151",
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
        trde_tern_rt,
        day2_avg_tern_rt => "2d_avg_tern_rt",
        day10_avg_tern_rt => "10d_avg_tern_rt",
        day20_avg_tern_rt => "20d_avg_tern_rt",
    }
);
