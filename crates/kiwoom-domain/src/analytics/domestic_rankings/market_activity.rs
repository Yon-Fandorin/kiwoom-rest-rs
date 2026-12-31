//! 국내 등락·호가·거래량·신용 비율 순위 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    analytics::validation::{field_guard, validate_relations},
};

endpoint!(
    /// [`ka00190`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka00190) 대량 체결 상위 종목
    Ka00190Request,
    Ka00190Response,
    Ka00190Row,
    "ka00190",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 코드 이외의 검색 조건에 빈 값이나 공백만 입력하면 거부
    required {
        mrkt_tp: (usize::MAX, &["000", "001", "101"], false),
        sort_tp: (usize::MAX, &["1", "2"], false),
        case_pric_tp: (
            usize::MAX,
            &["1", "2", "3", "4", "5", "10", "30", "50"],
            false
        ),
        trde_prica_tp: (
            usize::MAX,
            &["0", "3", "5", "10", "30", "50", "100", "-1"],
            false
        ),
        stk_tp: (
            usize::MAX,
            &[
                "0", "1", "3", "5", "6", "13", "12", "7", "8", "9", "11", "4", "14", "15", "20"
            ],
            false
        ),
        trde_qty_tp: (
            usize::MAX,
            &[
                "0", "10", "50", "100", "150", "200", "300", "500", "1000", "-1"
            ],
            false
        ),
        crd_tp: (
            usize::MAX,
            &["0", "9", "1", "2", "3", "4", "7", "5", "8"],
            false
        ),
        pric_tp: (
            usize::MAX,
            &["0", "1", "8", "2", "3", "4", "10", "5", "-1"],
            false
        ),
        mac_tp: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "-1"],
            false
        ),
        stex_tp: (usize::MAX, &["1", "2", "3"], false)
    },
    optional {
        price_cnd_tp: (usize::MAX, &["0", "1"], false),
        price_cnd_min: (usize::MAX, &[], false),
        price_cnd_max: (usize::MAX, &[], false),
        price_cnd_min_sign: (usize::MAX, &["0", "1"], false),
        price_cnd_max_sign: (usize::MAX, &["0", "1"], false),
        mac_cnd_tp: (usize::MAX, &["0", "1"], false),
        mac_cnd_min: (usize::MAX, &[], false),
        mac_cnd_max: (usize::MAX, &[], false),
        mac_cnd_min_sign: (usize::MAX, &["0", "1"], false),
        mac_cnd_max_sign: (usize::MAX, &["0", "1"], false),
        trde_prica_cnd_tp: (usize::MAX, &["0", "1"], false),
        trde_prica_cnd_min: (usize::MAX, &[], false),
        trde_prica_cnd_max: (usize::MAX, &[], false),
        trde_prica_cnd_min_sgin: (usize::MAX, &["0", "1"], false),
        trde_prica_cnd_max_sign: (usize::MAX, &["0", "1"], false),
        trde_qty_cnd_tp: (usize::MAX, &["0", "1"], false),
        trde_qty_cnd_min: (usize::MAX, &[], false),
        trde_qty_cnd_max: (usize::MAX, &[], false),
        trde_qty_cnd_min_sign: (usize::MAX, &["0", "1"], false),
        trde_qty_cnd_max_sign: (usize::MAX, &["0", "1"], false)
    },
    scalars {},
    result_list {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        buy_cnt,
        sel_cnt,
        pre,
        trde_prica
    }
);

endpoint!(
    /// [`ka00196`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka00196) 체결 금액대별 매매 비중
    Ka00196Request,
    Ka00196Response,
    Ka00196Row,
    "ka00196",
    /// `stk_cd`에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        stk_cd: (usize::MAX, &[], false)
    },
    scalars {},
    result_list {
        sel_trde_qty,
        buy_trde_qty,
        tot_trde_qty,
        sel_cnt,
        buy_cnt,
        tot_net_cnt,
        sel_rt,
        buy_rt,
        tot_net_rt,
        tot_avg_pric,
        mont_cntr_amt,
        sel_avg_pric,
        buy_avg_pric
    }
);

endpoint!(
    /// [`ka10020`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10020) 호가 잔량 상위 종목
    Ka10020Request,
    Ka10020Response,
    Ka10020Row,
    "ka10020",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["001", "101"], false),
        sort_tp: (1, &["1", "2", "3", "4"], false),
        trde_qty_tp: (4, &["0000", "0010", "0050", "00100"], false),
        stk_cnd: (1, &["0", "1", "5", "6", "7", "8", "9"], false),
        crd_cnd: (1, &["0", "1", "2", "3", "4", "7", "9"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    bid_req_upper {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        trde_qty,
        tot_sel_req,
        tot_buy_req,
        netprps_req,
        buy_rt
    }
);

endpoint!(
    /// [`ka10021`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10021) 호가 잔량 급증 종목
    Ka10021Request,
    Ka10021Response,
    Ka10021Row,
    "ka10021",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `tm_tp`에 빈 값이나 공백만 입력하거나 2자를 넘으면 거부
    required {
        mrkt_tp: (3, &["001", "101"], false),
        trde_tp: (1, &["1", "2"], false),
        sort_tp: (1, &["1", "2"], false),
        tm_tp: (2, &[], false),
        trde_qty_tp: (4, &["1", "5", "10", "50", "100"], false),
        stk_cnd: (1, &["0", "1", "5", "6", "7", "8", "9"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    bid_req_sdnin {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        int,
        now,
        sdnin_qty,
        sdnin_rt,
        tot_buy_qty
    }
);

endpoint!(
    /// [`ka10022`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10022) 잔량률 급증 종목
    Ka10022Request,
    Ka10022Response,
    Ka10022Row,
    "ka10022",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `tm_tp`에 빈 값이나 공백만 입력하거나 2자를 넘으면 거부
    required {
        mrkt_tp: (3, &["001", "101"], false),
        rt_tp: (1, &["1", "2"], false),
        tm_tp: (2, &[], false),
        trde_qty_tp: (1, &["5", "10", "50", "100"], false),
        stk_cnd: (1, &["0", "1", "5", "6", "7", "8", "9"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    req_rt_sdnin {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        int,
        now_rt,
        sdnin_rt,
        tot_sel_req,
        tot_buy_req
    }
);

endpoint!(
    /// [`ka10023`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10023) 거래량 급증 종목
    Ka10023Request,
    Ka10023Response,
    Ka10023Row,
    "ka10023",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `tm`에 빈 값이나 공백만 입력하거나 2자를 넘으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        sort_tp: (1, &["1", "2", "3", "4"], false),
        tm_tp: (1, &["1", "2"], false),
        trde_qty_tp: (
            1,
            &["5", "10", "50", "100", "200", "300", "500", "1000"],
            false
        ),
        stk_cnd: (
            1,
            &[
                "0", "1", "3", "11", "4", "5", "6", "13", "12", "7", "8", "9", "17", "14", "18",
                "15", "20"
            ],
            false
        ),
        pric_tp: (1, &["0", "2", "5", "6", "8", "9"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {
        tm: (2, &[], false)
    },
    scalars {},
    trde_qty_sdnin {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        prev_trde_qty,
        now_trde_qty,
        sdnin_qty,
        sdnin_rt
    }
);

endpoint!(
    /// [`ka10027`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10027) 전일 대비 등락률 상위 종목
    Ka10027Request,
    Ka10027Response,
    Ka10027Row,
    "ka10027",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        sort_tp: (1, &["1", "2", "3", "4", "5"], false),
        trde_qty_cnd: (
            5,
            &[
                "0000", "0010", "0050", "0100", "0150", "0200", "0300", "0500", "1000"
            ],
            false
        ),
        stk_cnd: (
            2,
            &[
                "0", "1", "4", "3", "5", "6", "7", "8", "9", "11", "12", "13", "14", "15", "16"
            ],
            false
        ),
        crd_cnd: (1, &["0", "1", "2", "3", "4", "7", "9"], false),
        updown_incls: (2, &["0", "1"], false),
        pric_cnd: (2, &["0", "1", "2", "3", "4", "5", "8", "10"], false),
        trde_prica_cnd: (
            4,
            &[
                "0", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    pred_pre_flu_rt_upper {
        stk_cls,
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        sel_req,
        buy_req,
        now_trde_qty,
        cntr_str,
        cnt
    }
);

endpoint!(
    /// [`ka10029`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10029) 예상 체결 등락률 상위 종목
    Ka10029Request,
    Ka10029Response,
    Ka10029Row,
    "ka10029",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        sort_tp: (1, &["1", "2", "3", "4", "5", "6", "7", "8"], false),
        trde_qty_cnd: (5, &["0", "1", "3", "5", "10", "50", "100"], false),
        stk_cnd: (
            2,
            &[
                "0", "1", "3", "4", "5", "6", "7", "8", "9", "11", "12", "13", "14", "15", "16"
            ],
            false
        ),
        crd_cnd: (1, &["0", "1", "2", "3", "4", "5", "7", "8", "9"], false),
        pric_cnd: (2, &["0", "1", "2", "3", "4", "5", "8", "10"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    exp_cntr_flu_rt_upper {
        stk_cd,
        stk_nm,
        exp_cntr_pric,
        base_pric,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        exp_cntr_qty,
        sel_req,
        sel_bid,
        buy_bid,
        buy_req
    }
);

endpoint!(
    /// [`ka10030`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10030) 당일 거래량 상위 종목
    Ka10030Request,
    Ka10030Response,
    Ka10030Row,
    "ka10030",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        sort_tp: (1, &["1", "2", "3"], false),
        mang_stk_incls: (
            1,
            &[
                "0", "1", "3", "11", "4", "5", "6", "13", "12", "7", "8", "9", "14", "15", "16"
            ],
            false
        ),
        crd_tp: (1, &["0", "9", "1", "2", "3", "4", "8"], false),
        trde_qty_tp: (
            1,
            &["0", "5", "10", "50", "100", "200", "300", "500", "1000"],
            false
        ),
        pric_tp: (
            1,
            &["0", "1", "2", "3", "4", "5", "6", "10", "7", "8", "9"],
            false
        ),
        trde_prica_tp: (
            1,
            &[
                "0", "1", "3", "4", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        mrkt_open_tp: (1, &["0", "1", "2", "3"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    tdy_trde_qty_upper {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        pred_rt,
        trde_tern_rt,
        trde_amt,
        opmr_trde_qty,
        opmr_pred_rt,
        opmr_trde_rt,
        opmr_trde_amt,
        af_mkrt_trde_qty,
        af_mkrt_pred_rt,
        af_mkrt_trde_rt,
        af_mkrt_trde_amt,
        bf_mkrt_trde_qty,
        bf_mkrt_pred_rt,
        bf_mkrt_trde_rt,
        bf_mkrt_trde_amt
    }
);

endpoint!(
    /// [`ka10031`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10031) 전일 거래량 상위 종목
    Ka10031Request,
    Ka10031Response,
    Ka10031Row,
    "ka10031",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 시작·종료 순위가 세 자 이내의 0~100 정수가 아니거나 시작 순위가 종료 순위보다 크면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        qry_tp: (1, &["1", "2"], false),
        rank_strt: (3, &[], false),
        rank_end: (3, &[], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    pred_trde_qty_upper {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        trde_qty
    }
);

endpoint!(
    /// [`ka10032`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10032) 거래대금 상위 종목
    Ka10032Request,
    Ka10032Response,
    Ka10032Row,
    "ka10032",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        mang_stk_incls: (1, &["0", "1"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    trde_prica_upper {
        stk_cd,
        now_rank,
        pred_rank,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        sel_bid,
        buy_bid,
        now_trde_qty,
        pred_trde_qty,
        trde_prica
    }
);

endpoint!(
    /// [`ka10033`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10033) 신용 비율 상위 종목
    Ka10033Request,
    Ka10033Response,
    Ka10033Row,
    "ka10033",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        trde_qty_tp: (
            3,
            &["0", "10", "50", "100", "200", "300", "500", "1000"],
            false
        ),
        stk_cnd: (1, &["0", "1", "5", "6", "7", "8", "9"], false),
        updown_incls: (1, &["0", "1"], false),
        crd_cnd: (1, &["0", "1", "2", "3", "4", "7", "9"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    crd_rt_upper {
        stk_infr,
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        crd_rt,
        sel_req,
        buy_req,
        now_trde_qty
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/05/ka11310 (확인일: 2026-12-29)
endpoint!(
    /// [`ka11310`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka11310) 애프터마켓 등락률 상위 종목
    Ka11310Request,
    Ka11310Response,
    Ka11310Row,
    "ka11310",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 코드 이외의 검색 조건에 빈 값이나 공백만 입력하면 거부
    required {},
    optional {
        mrkt_tp: (usize::MAX, &["000", "001", "101"], false),
        qry_tp: (usize::MAX, &["1", "2", "3", "4", "5"], false),
        updown_incls: (usize::MAX, &["0", "1"], false),
        stk_tp: (
            usize::MAX,
            &[
                "0", "1", "3", "4", "5", "6", "7", "8", "9", "11", "12", "13", "14", "15", "16",
                "20"
            ],
            false
        ),
        trde_qty_tp: (
            usize::MAX,
            &["0", "10", "50", "100", "200", "300", "500", "1000"],
            false
        ),
        crd_tp: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "7", "8", "9"],
            false
        ),
        pric_tp: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "8", "10"],
            false
        ),
        pric_cnd_usr: (usize::MAX, &["0", "1"], false),
        price_cnd_min: (usize::MAX, &[], false),
        price_cnd_min_sign: (usize::MAX, &["0", "1"], false),
        price_cnd_max_sign: (usize::MAX, &["0", "1"], false),
        price_cnd_max: (usize::MAX, &[], false),
        mac_tp: (
            usize::MAX,
            &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"],
            false
        ),
        mac_cnd_usr: (usize::MAX, &["0", "1"], false),
        mac_cnd_min: (usize::MAX, &[], false),
        mac_cnd_min_sign: (usize::MAX, &["0", "1"], false),
        mac_cnd_max_sign: (usize::MAX, &["0", "1"], false),
        mac_cnd_max: (usize::MAX, &[], false),
        trde_prica_tp: (
            usize::MAX,
            &[
                "0", "3", "5", "10", "30", "50", "100", "300", "500", "1000", "3000", "5000"
            ],
            false
        ),
        trde_prica_cnd_usr: (usize::MAX, &["0", "1"], false),
        trde_prica_cnd_min: (usize::MAX, &[], false),
        trde_prica_cnd_min_sgin: (usize::MAX, &["0", "1"], false),
        trde_prica_cnd_max_sign: (usize::MAX, &["0", "1"], false),
        trde_prica_cnd_max: (usize::MAX, &[], false),
        stex_tp: (usize::MAX, &["3"], false)
    },
    scalars {},
    result_list {
        rank,
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        sel_req,
        buy_req,
        trde_qty,
        cntr_str,
        pred_rt,
        trde_prica
    }
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/05/ka11370 (확인일: 2026-12-29)
endpoint!(
    /// [`ka11370`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka11370) KRX·NXT 괴리율 순위
    Ka11370Request,
    Ka11370Response,
    Ka11370Row,
    "ka11370",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    required {},
    optional {
        mrkt_tp: (usize::MAX, &["0", "001", "101"], false),
        sort_tp_1: (usize::MAX, &["1", "2"], false),
        sort_tp_2: (usize::MAX, &["1", "2"], false),
        dt: (usize::MAX, &[], true),
        krx_after_tp: (usize::MAX, &["0", "1"], false)
    },
    scalars {},
    result_list {
        rank,
        stk_cd,
        stk_nm,
        nxt_cur_prc,
        nxt_pred_pre_sig,
        nxt_pred_pre,
        nxt_flu_rt,
        nxt_trde_qty,
        nxt_trde_prica,
        krx_cur_prc,
        krx_pred_pre_sig,
        krx_pred_pre,
        krx_flu_rt,
        krx_trde_qty,
        krx_trde_prica,
        disp_gap,
        disp_rt
    }
);
