//! 미국주식 인기 종목과 키움 거래 상위 순위 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    analytics::validation::{field_guard, validate_relations},
};

endpoint!(
    /// [`usa01980`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa01980) 미국 주식 실시간 조회 순위
    Usa01980Request,
    Usa01980Response,
    Usa01980Row,
    "usa01980",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {},
    optional {
        svc_type: (4, &["B286", "B281", "B282", "B283", "B284"], false)
    },
    scalars {
        base_date,
        base_time
    },
    result_list {
        rank,
        stk_cd,
        stk_nm,
        sign,
        chg_val,
        curr_pric,
        sign_for_gjga,
        diff_rate_for_gjga,
        sign_for_prev,
        diff_rate_for_prev,
        stex_tp
    }
);

endpoint!(
    /// [`usa01990`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa01990) 미국 주식 관심종목 등록 순위
    Usa01990Request,
    Usa01990Response,
    Usa01990Row,
    "usa01990",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {},
    optional {
        dt_unit_tp: (usize::MAX, &["D", "W", "M"], false),
        stk_tp: (usize::MAX, &["A", "S", "E"], false)
    },
    scalars {},
    result_list {
        rank,
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        rank_flu_sig,
        rank_flu,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt
    }
);

endpoint!(
    /// [`usa20880`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20880) 키움 미국 주식 거래 상위 종목
    Usa20880Request,
    Usa20880Response,
    Usa20880Row,
    "usa20880",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `qry_tp`가 6·7일 때 지정한 `dt_unit_tp`가 5·6·7·8 이외의 값이면 거부
    required {},
    optional {
        qry_tp: (usize::MAX, &["1", "2", "3", "4", "5", "6", "7"], false),
        dt_unit_tp: (usize::MAX, &["1", "2", "3", "4", "5", "6", "7", "8"], false)
    },
    scalars {},
    result_list {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        kw_high_rank,
        kw_high_rank_sig,
        kw_high_rank_hl,
        cur_prc,
        flu_rt
    }
);

endpoint!(
    /// [`usa20881`](https://openapi.kiwoom.com/guide/apiGuideContents/35/usa20881) 키움 미국 ETF 거래 상위 종목
    Usa20881Request,
    Usa20881Response,
    Usa20881Row,
    "usa20881",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `qry_tp`가 6·7일 때 지정한 `dt_unit_tp`가 5·6·7·8 이외의 값이면 거부
    required {},
    optional {
        qry_tp: (usize::MAX, &["1", "2", "3", "4", "5", "6", "7"], false),
        dt_unit_tp: (usize::MAX, &["1", "2", "3", "4", "5", "6", "7", "8"], false)
    },
    scalars {},
    result_list {
        stex_tp,
        stk_cd,
        stk_nm,
        stk_enm,
        kw_high_rank,
        kw_high_rank_sig,
        kw_high_rank_hl,
        cur_prc,
        flu_rt
    }
);
