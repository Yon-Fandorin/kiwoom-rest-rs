//! 공매도·외국인·기관·대차 흐름의 조회 계약
//! 금액·수량은 원본 문자열로 보존
//! 평가나 원장 값은 추론하지 않음

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    analytics::validation::{field_guard, validate_relations},
};

endpoint!(
    /// [`ka10014`](https://openapi.kiwoom.com/guide/apiGuideContents/17/ka10014) 공매도 추이
    Ka10014Request,
    Ka10014Response,
    Ka10014Row,
    "ka10014",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `stk_cd`에 빈 값이나 공백만 입력하거나 20자를 넘으면 거부
    /// - `strt_dt`·`end_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    required {
        stk_cd: (20, &[], false),
        strt_dt: (8, &[], true),
        end_dt: (8, &[], true)
    },
    optional {
        tm_tp: (1, &["0", "1"], false)
    },
    scalars {},
    shrts_trnsn {
        dt,
        close_pric,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        shrts_qty,
        ovr_shrts_qty,
        trde_wght,
        shrts_trde_prica,
        shrts_avg_pric
    }
);

endpoint!(
    /// [`ka10008`](https://openapi.kiwoom.com/guide/apiGuideContents/03/ka10008) 외국인의 종목별 매매 동향
    Ka10008Request,
    Ka10008Response,
    Ka10008Row,
    "ka10008",
    /// `stk_cd`에 빈 값이나 공백만 입력하거나 20자를 넘으면 거부
    required {
        stk_cd: (20, &[], false)
    },
    optional {},
    scalars {},
    stk_frgnr {
        dt,
        close_pric,
        pred_pre,
        trde_qty,
        chg_qty,
        poss_stkcnt,
        wght,
        gain_pos_stkcnt,
        frgnr_limit,
        frgnr_limit_irds,
        limit_exh_rt
    }
);

endpoint!(
    /// [`ka10131`](https://openapi.kiwoom.com/guide/apiGuideContents/03/ka10131) 기관·외국인 연속 매매 현황
    Ka10131Request,
    Ka10131Response,
    Ka10131Row,
    "ka10131",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `strt_dt`·`end_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    /// - `dt`가 0일 때 시작일이나 종료일을 생략하면 거부
    required {
        dt: (3, &["1", "3", "5", "10", "20", "120", "0"], false),
        mrkt_tp: (3, &["001", "101"], false),
        netslmt_tp: (1, &["2"], false),
        stk_inds_tp: (1, &["0", "1"], false),
        amt_qty_tp: (1, &["0", "1"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {
        strt_dt: (8, &[], true),
        end_dt: (8, &[], true)
    },
    scalars {},
    orgn_frgnr_cont_trde_prst {
        rank,
        stk_cd,
        stk_nm,
        prid_stkpc_flu_rt,
        orgn_nettrde_amt,
        orgn_nettrde_qty,
        orgn_cont_netprps_dys,
        orgn_cont_netprps_qty,
        orgn_cont_netprps_amt,
        frgnr_nettrde_qty,
        frgnr_nettrde_amt,
        frgnr_cont_netprps_dys,
        frgnr_cont_netprps_qty,
        frgnr_cont_netprps_amt,
        nettrde_qty,
        nettrde_amt,
        tot_cont_netprps_dys,
        tot_cont_nettrde_qty,
        tot_cont_netprps_amt
    }
);

endpoint!(
    /// [`ka52301`](https://openapi.kiwoom.com/guide/apiGuideContents/03/ka52301) 금현물 투자자 현황
    Ka52301Request,
    Ka52301Response,
    Ka52301Row,
    "ka52301",
    /// 검사할 입력 필드 없음
    required {},
    optional {},
    scalars {},
    inve_trad_stat {
        all_dfrt_trst_sell_qty,
        sell_qty_irds,
        all_dfrt_trst_sell_amt,
        sell_amt_irds,
        all_dfrt_trst_buy_qty,
        buy_qty_irds,
        all_dfrt_trst_buy_amt,
        buy_amt_irds,
        all_dfrt_trst_netprps_qty,
        netprps_qty_irds,
        all_dfrt_trst_netprps_amt,
        netprps_amt_irds,
        sell_uv,
        buy_uv,
        stk_nm,
        acc_netprps_amt,
        acc_netprps_qty,
        stk_cd
    }
);

endpoint!(
    /// [`ka10068`](https://openapi.kiwoom.com/guide/apiGuideContents/12/ka10068) 대차거래 추이
    Ka10068Request,
    Ka10068Response,
    Ka10068Row,
    "ka10068",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `strt_dt`·`end_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    required {
        all_tp: (6, &["1"], false)
    },
    optional {
        strt_dt: (8, &[], true),
        end_dt: (8, &[], true)
    },
    scalars {},
    dbrt_trde_trnsn {
        dt,
        dbrt_trde_cntrcnt,
        dbrt_trde_rpy,
        dbrt_trde_irds,
        rmnd,
        remn_amt
    }
);

endpoint!(
    /// [`ka10069`](https://openapi.kiwoom.com/guide/apiGuideContents/12/ka10069) 대차거래 상위 10개 종목
    Ka10069Request,
    Ka10069Response,
    Ka10069Row,
    "ka10069",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `strt_dt`·`end_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    required {
        strt_dt: (8, &[], true),
        mrkt_tp: (3, &["001", "101"], false)
    },
    optional {
        end_dt: (8, &[], true)
    },
    scalars {
        dbrt_trde_cntrcnt_sum,
        dbrt_trde_rpy_sum,
        rmnd_sum,
        remn_amt_sum,
        dbrt_trde_cntrcnt_rt,
        dbrt_trde_rpy_rt,
        rmnd_rt,
        remn_amt_rt
    },
    dbrt_trde_upper_10stk {
        stk_nm,
        stk_cd,
        dbrt_trde_cntrcnt,
        dbrt_trde_rpy,
        rmnd,
        remn_amt
    }
);

endpoint!(
    /// [`ka20068`](https://openapi.kiwoom.com/guide/apiGuideContents/12/ka20068) 종목별 대차거래 추이
    Ka20068Request,
    Ka20068Response,
    Ka20068Row,
    "ka20068",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 종목코드가 공백뿐이거나 문자 수가 6이 아니면 거부
    /// - `strt_dt`·`end_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    required {
        stk_cd: (6, &[], false)
    },
    optional {
        strt_dt: (8, &[], true),
        end_dt: (8, &[], true),
        all_tp: (1, &["0"], false)
    },
    scalars {},
    dbrt_trde_trnsn {
        dt,
        dbrt_trde_cntrcnt,
        dbrt_trde_rpy,
        dbrt_trde_irds,
        rmnd,
        remn_amt
    }
);

endpoint!(
    /// [`ka90012`](https://openapi.kiwoom.com/guide/apiGuideContents/12/ka90012) 대차거래 내역
    Ka90012Request,
    Ka90012Response,
    Ka90012Row,
    "ka90012",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    required {
        dt: (8, &[], true),
        mrkt_tp: (3, &["001", "101"], false)
    },
    optional {},
    scalars {},
    dbrt_trde_prps {
        stk_nm,
        stk_cd,
        dbrt_trde_cntrcnt,
        dbrt_trde_rpy,
        rmnd,
        remn_amt
    }
);
