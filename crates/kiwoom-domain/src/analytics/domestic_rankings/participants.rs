//! 국내 외국인·기관·회원사·투자자별 매매 순위 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use crate::{
    ClientError,
    analytics::validation::{field_guard, validate_relations},
};

endpoint!(
    /// [`ka04196`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka04196) 수익률 상위 고객의 매매 내역
    Ka04196Request,
    Ka04196Response,
    Ka04196Row,
    "ka04196",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `stk_cd`에 빈 값이나 공백만 입력하면 거부
    /// - `st_dt`·`ed_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    required {},
    optional {
        stk_cd: (usize::MAX, &[], false),
        st_dt: (usize::MAX, &[], true),
        ed_dt: (usize::MAX, &[], true),
        qry_tp: (usize::MAX, &["0", "1", "2", "3", "4", "5", "6"], false),
        stex_tp: (usize::MAX, &["1", "2", "3"], false)
    },
    scalars {},
    result_list {
        rank,
        stk_cd,
        stk_nm,
        cur_pric,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        buy_qty,
        sel_qty,
        netprps_qty,
        buy_amt,
        sell_amt,
        netprps_amt,
        acct_qty,
        qty,
        avg_pur_pric,
        prft_rt
    }
);

endpoint!(
    /// [`ka10034`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10034) 기간별 외국인 매매 상위 종목
    Ka10034Request,
    Ka10034Response,
    Ka10034Row,
    "ka10034",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        trde_tp: (1, &["1", "2", "3"], false),
        dt: (2, &["0", "1", "5", "10", "20", "60"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    for_dt_trde_upper {
        rank,
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        sel_bid,
        buy_bid,
        trde_qty,
        netprps_qty,
        gain_pos_stkcnt
    }
);

endpoint!(
    /// [`ka10035`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10035) 외국인 연속 순매매 상위 종목
    Ka10035Request,
    Ka10035Response,
    Ka10035Row,
    "ka10035",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        trde_tp: (1, &["1", "2"], false),
        base_dt_tp: (1, &["0", "1"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    for_cont_nettrde_upper {
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        dm1,
        dm2,
        dm3,
        tot,
        limit_exh_rt,
        pred_pre_1,
        pred_pre_2,
        pred_pre_3
    }
);

endpoint!(
    /// [`ka10036`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10036) 외국인 한도 소진율 증가 상위 종목
    Ka10036Request,
    Ka10036Response,
    Ka10036Row,
    "ka10036",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        dt: (2, &["0", "1", "5", "10", "20", "60"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    for_limit_exh_rt_incrs_upper {
        rank,
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        trde_qty,
        poss_stkcnt,
        gain_pos_stkcnt,
        base_limit_exh_rt,
        limit_exh_rt,
        exh_rt_incrs
    }
);

endpoint!(
    /// [`ka10037`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10037) 외국계 창구 매매 상위 종목
    Ka10037Request,
    Ka10037Response,
    Ka10037Row,
    "ka10037",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        dt: (2, &["0", "1", "5", "10", "20", "60"], false),
        trde_tp: (1, &["1", "2", "3", "4"], false),
        sort_tp: (1, &["1", "2"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    frgn_wicket_trde_upper {
        rank,
        stk_cd,
        stk_nm,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        sel_trde_qty,
        buy_trde_qty,
        netprps_trde_qty,
        netprps_prica,
        trde_qty,
        trde_prica
    }
);

endpoint!(
    /// [`ka10038`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10038) 종목별 증권사 순위
    Ka10038Request,
    Ka10038Response,
    Ka10038Row,
    "ka10038",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 종목코드가 비었거나 공백뿐이거나 6자를 넘으면 거부하되 ASCII 숫자 6자리 뒤의
    ///   `_NX`·`_AL`은 허용
    /// - `strt_dt`·`end_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    /// - 시작일과 종료일을 모두 지정하고 `dt`에 빈 문자열 이외의 값을 넣으면 거부
    required {
        stk_cd: (6, &[], false),
        qry_tp: (1, &["1", "2"], false)
    },
    optional {
        strt_dt: (8, &[], true),
        end_dt: (8, &[], true),
        dt: (2, &["", "1", "4", "9", "19", "39", "59", "119"], false)
    },
    scalars {
        rank_1,
        rank_2,
        rank_3,
        prid_trde_qty
    },
    stk_sec_rank {
        rank,
        mmcm_nm,
        buy_qty,
        sell_qty,
        acc_netprps_qty
    }
);

endpoint!(
    /// [`ka10039`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10039) 증권사별 매매 상위 종목
    Ka10039Request,
    Ka10039Response,
    Ka10039Row,
    "ka10039",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `mmcm_cd`에 빈 값이나 공백만 입력하거나 3자를 넘으면 거부
    required {
        mmcm_cd: (3, &[], false),
        trde_qty_tp: (4, &["0", "5", "10", "50", "100", "500", "1000"], false),
        trde_tp: (2, &["1", "2"], false),
        dt: (2, &["0", "1", "5", "10", "60"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {},
    scalars {},
    sec_trde_upper {
        rank,
        stk_cd,
        stk_nm,
        prid_stkpc_flu,
        flu_rt,
        prid_trde_qty,
        netprps,
        buy_trde_qty,
        sel_trde_qty,
        netprps_amt,
        buy_amt,
        sell_amt
    }
);

endpoint!(
    /// [`ka10040`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10040) 당일 주요 거래원
    Ka10040Request,
    Ka10040Response,
    Ka10040Row,
    "ka10040",
    /// 종목코드가 비었거나 공백뿐이거나 6자를 넘으면 거부하되 ASCII 숫자 6자리 뒤의 `_NX`·`_AL`은
    /// 허용
    required {
        stk_cd: (6, &[], false)
    },
    optional {},
    scalars {
        sel_trde_ori_irds_1,
        sel_trde_ori_qty_1,
        sel_trde_ori_1,
        sel_trde_ori_cd_1,
        buy_trde_ori_1,
        buy_trde_ori_cd_1,
        buy_trde_ori_qty_1,
        buy_trde_ori_irds_1,
        sel_trde_ori_irds_2,
        sel_trde_ori_qty_2,
        sel_trde_ori_2,
        sel_trde_ori_cd_2,
        buy_trde_ori_2,
        buy_trde_ori_cd_2,
        buy_trde_ori_qty_2,
        buy_trde_ori_irds_2,
        sel_trde_ori_irds_3,
        sel_trde_ori_qty_3,
        sel_trde_ori_3,
        sel_trde_ori_cd_3,
        buy_trde_ori_3,
        buy_trde_ori_cd_3,
        buy_trde_ori_qty_3,
        buy_trde_ori_irds_3,
        sel_trde_ori_irds_4,
        sel_trde_ori_qty_4,
        sel_trde_ori_4,
        sel_trde_ori_cd_4,
        buy_trde_ori_4,
        buy_trde_ori_cd_4,
        buy_trde_ori_qty_4,
        buy_trde_ori_irds_4,
        sel_trde_ori_irds_5,
        sel_trde_ori_qty_5,
        sel_trde_ori_5,
        sel_trde_ori_cd_5,
        buy_trde_ori_5,
        buy_trde_ori_cd_5,
        buy_trde_ori_qty_5,
        buy_trde_ori_irds_5,
        frgn_sel_prsm_sum_chang,
        frgn_sel_prsm_sum,
        frgn_buy_prsm_sum,
        frgn_buy_prsm_sum_chang
    },
    tdy_main_trde_ori {
        sel_scesn_tm,
        sell_qty,
        sel_upper_scesn_ori,
        buy_scesn_tm,
        buy_qty,
        buy_upper_scesn_ori,
        qry_dt,
        qry_tm
    }
);

endpoint!(
    /// [`ka10042`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10042) 거래원 순매수 순위
    Ka10042Request,
    Ka10042Response,
    Ka10042Row,
    "ka10042",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - 종목코드가 비었거나 공백뿐이거나 6자를 넘으면 거부하되 ASCII 숫자 6자리 뒤의
    ///   `_NX`·`_AL`은 허용
    /// - `strt_dt`·`end_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    /// - `qry_dt_tp`가 1일 때 시작일이나 종료일을 생략하면 거부
    required {
        stk_cd: (6, &[], false),
        qry_dt_tp: (1, &["0", "1"], false),
        pot_tp: (1, &["0", "1"], false),
        sort_base: (1, &["1", "2"], false)
    },
    optional {
        strt_dt: (8, &[], true),
        end_dt: (8, &[], true),
        dt: (4, &["5", "10", "20", "40", "60", "120"], false)
    },
    scalars {},
    netprps_trde_ori_rank {
        rank,
        mmcm_cd,
        mmcm_nm
    }
);

endpoint!(
    /// [`ka10053`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10053) 당일 상위 이탈 거래원
    Ka10053Request,
    Ka10053Response,
    Ka10053Row,
    "ka10053",
    /// 종목코드가 비었거나 공백뿐이거나 6자를 넘으면 거부하되 ASCII 숫자 6자리 뒤의 `_NX`·`_AL`은
    /// 허용
    required {
        stk_cd: (6, &[], false)
    },
    optional {},
    scalars {},
    tdy_upper_scesn_ori {
        sel_scesn_tm,
        sell_qty,
        sel_upper_scesn_ori,
        buy_scesn_tm,
        buy_qty,
        buy_upper_scesn_ori,
        qry_dt,
        qry_tm
    }
);

endpoint!(
    /// [`ka10062`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10062) 동일 순매매 순위
    Ka10062Request,
    Ka10062Response,
    Ka10062Row,
    "ka10062",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `strt_dt`·`end_dt`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    /// - 시작일이 종료일보다 늦으면 거부
    required {
        strt_dt: (8, &[], true),
        mrkt_tp: (3, &["000", "001", "101"], false),
        trde_tp: (1, &["1", "2"], false),
        sort_cnd: (1, &["1", "2"], false),
        unit_tp: (1, &["1", "1000"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {
        end_dt: (8, &[], true)
    },
    scalars {},
    eql_nettrde_rank {
        stk_cd,
        rank,
        stk_nm,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        orgn_nettrde_qty,
        orgn_nettrde_amt,
        orgn_nettrde_avg_pric,
        for_nettrde_qty,
        for_nettrde_amt,
        for_nettrde_avg_pric,
        nettrde_qty,
        nettrde_amt
    }
);

endpoint!(
    /// [`ka10065`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka10065) 투자자별 장중 매매 상위 종목
    Ka10065Request,
    Ka10065Response,
    Ka10065Row,
    "ka10065",
    /// 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    required {
        trde_tp: (1, &["1", "2"], false),
        mrkt_tp: (3, &["000", "001", "101"], false),
        orgn_tp: (
            4,
            &[
                "9000", "9100", "1000", "3000", "5000", "4000", "2000", "6000", "7000", "7100",
                "9999"
            ],
            false
        )
    },
    optional {
        amt_qty_tp: (1, &["1", "2"], false)
    },
    scalars {},
    opmr_invsr_trde_upper {
        stk_cd,
        stk_nm,
        sel_qty,
        buy_qty,
        netslmt
    }
);

endpoint!(
    /// [`ka90009`](https://openapi.kiwoom.com/guide/apiGuideContents/05/ka90009) 외국인·기관 매매 상위 종목
    Ka90009Request,
    Ka90009Response,
    Ka90009Row,
    "ka90009",
    /// - 선택 코드가 해당 필드의 허용 목록에 없으면 거부
    /// - `date`에 유효한 `YYYYMMDD` 날짜가 아닌 값을 입력하면 거부
    required {
        mrkt_tp: (3, &["000", "001", "101"], false),
        amt_qty_tp: (1, &["1", "2"], false),
        qry_dt_tp: (1, &["0", "1"], false),
        stex_tp: (1, &["1", "2", "3"], false)
    },
    optional {
        date: (8, &[], true)
    },
    scalars {},
    frgnr_orgn_trde_upper {
        for_netslmt_stk_cd,
        for_netslmt_stk_nm,
        for_netslmt_amt,
        for_netslmt_qty,
        for_netprps_stk_cd,
        for_netprps_stk_nm,
        for_netprps_amt,
        for_netprps_qty,
        orgn_netslmt_stk_cd,
        orgn_netslmt_stk_nm,
        orgn_netslmt_amt,
        orgn_netslmt_qty,
        orgn_netprps_stk_cd,
        orgn_netprps_stk_nm,
        orgn_netprps_amt,
        orgn_netprps_qty
    }
);
