//! 미국주식 호가 잔량 순위 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    analytics::validation::{field_guard, validate_relations},
};

endpoint!(
    /// [`usa24200`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24200) 미국 주식·업종 호가 잔량 순위
    Usa24200Request,
    Usa24200Response,
    Usa24200Row,
    "usa24200",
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
        sort_tp: (usize::MAX, &["1", "2", "3", "4"], false)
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
        acc_trde_qty,
        tot_sel_req,
        tot_buy_req,
        buy_req,
        buy_rt,
        sel_req,
        sel_rt,
        cntr_tm
    }
);

endpoint!(
    /// [`usa24201`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa24201) 미국 ETF 호가 잔량 순위
    Usa24201Request,
    Usa24201Response,
    Usa24201Row,
    "usa24201",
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
        sort_tp: (usize::MAX, &["1", "2", "3", "4"], false)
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
        acc_trde_qty,
        tot_sel_req,
        tot_buy_req,
        buy_req,
        buy_rt,
        sel_req,
        sel_rt,
        cntr_tm
    }
);
