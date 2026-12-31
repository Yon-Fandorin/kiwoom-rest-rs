//! 국내 업종 시세 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::check_field;
use crate::ClientError;

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/04/ka10010 (확인일: 2026-10-12)
request!(
    /// [`ka10010`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka10010) 업종별 프로그램 매매 요청
    Ka10010Request,
    /// `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    {
        stk_cd => (20, &[], false)
    }, {}
);

response!(
    /// [`ka10010`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka10010) 업종별 프로그램 매매 응답
    Ka10010Response {
        dfrt_trst_sell_qty => "dfrt_trst_sell_qty",
        dfrt_trst_sell_amt => "dfrt_trst_sell_amt",
        dfrt_trst_buy_qty => "dfrt_trst_buy_qty",
        dfrt_trst_buy_amt => "dfrt_trst_buy_amt",
        dfrt_trst_netprps_qty => "dfrt_trst_netprps_qty",
        dfrt_trst_netprps_amt => "dfrt_trst_netprps_amt",
        ndiffpro_trst_sell_qty => "ndiffpro_trst_sell_qty",
        ndiffpro_trst_sell_amt => "ndiffpro_trst_sell_amt",
        ndiffpro_trst_buy_qty => "ndiffpro_trst_buy_qty",
        ndiffpro_trst_buy_amt => "ndiffpro_trst_buy_amt",
        ndiffpro_trst_netprps_qty => "ndiffpro_trst_netprps_qty",
        ndiffpro_trst_netprps_amt => "ndiffpro_trst_netprps_amt",
        all_dfrt_trst_sell_qty => "all_dfrt_trst_sell_qty",
        all_dfrt_trst_sell_amt => "all_dfrt_trst_sell_amt",
        all_dfrt_trst_buy_qty => "all_dfrt_trst_buy_qty",
        all_dfrt_trst_buy_amt => "all_dfrt_trst_buy_amt",
        all_dfrt_trst_netprps_qty => "all_dfrt_trst_netprps_qty",
        all_dfrt_trst_netprps_amt => "all_dfrt_trst_netprps_amt"
    } {}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/04/ka10051 (확인일: 2026-10-12)
request!(
    /// [`ka10051`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka10051) 업종별 투자자 순매수 요청
    Ka10051Request,
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `mrkt_tp`·`amt_qty_tp`·`stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        mrkt_tp => (1, &["0", "1"], false),
        amt_qty_tp => (1, &["0", "1"], false),
        stex_tp => (1, &["1", "2", "3"], false)
    }, {
        base_dt => (8, &[], true)
    }
);

raw_row!(
    /// [`ka10051`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka10051) 업종별 투자자 순매수 응답 행
    SectorNetBuyingRow {
        inds_cd => "inds_cd",
        inds_nm => "inds_nm",
        cur_prc => "cur_prc",
        pre_smbol => "pre_smbol",
        pred_pre => "pred_pre",
        flu_rt => "flu_rt",
        trde_qty => "trde_qty",
        sc_netprps => "sc_netprps",
        insrnc_netprps => "insrnc_netprps",
        invtrt_netprps => "invtrt_netprps",
        bank_netprps => "bank_netprps",
        jnsinkm_netprps => "jnsinkm_netprps",
        endw_netprps => "endw_netprps",
        etc_corp_netprps => "etc_corp_netprps",
        ind_netprps => "ind_netprps",
        frgnr_netprps => "frgnr_netprps",
        native_trmt_frgnr_netprps => "native_trmt_frgnr_netprps",
        natn_netprps => "natn_netprps",
        samo_fund_netprps => "samo_fund_netprps",
        orgn_netprps => "orgn_netprps"
    }
);

response!(
    /// [`ka10051`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka10051) 업종별 투자자 순매수 응답
    Ka10051Response {} {inds_netprps => SectorNetBuyingRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20001 (확인일: 2026-10-12)
request!(
    /// [`ka20001`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20001) 업종 현재가 요청
    Ka20001Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 3자를 넘으면 거부
    /// - `mrkt_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        mrkt_tp => (1, &["0", "1", "2"], false),
        inds_cd => (3, &[], false)
    }, {}
);

raw_row!(
    /// [`ka20001`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20001) 업종 현재가 응답 행
    SectorIntradayRow {
        tm_n => "tm_n",
        cur_prc_n => "cur_prc_n",
        pred_pre_sig_n => "pred_pre_sig_n",
        pred_pre_n => "pred_pre_n",
        flu_rt_n => "flu_rt_n",
        trde_qty_n => "trde_qty_n",
        acc_trde_qty_n => "acc_trde_qty_n"
    }
);

response!(
    /// [`ka20001`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20001) 업종 현재가 응답
    Ka20001Response {
        cur_prc => "cur_prc",
        pred_pre_sig => "pred_pre_sig",
        pred_pre => "pred_pre",
        flu_rt => "flu_rt",
        trde_qty => "trde_qty",
        trde_prica => "trde_prica",
        trde_frmatn_stk_num => "trde_frmatn_stk_num",
        trde_frmatn_rt => "trde_frmatn_rt",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        upl => "upl",
        rising => "rising",
        stdns => "stdns",
        fall => "fall",
        lst => "lst",
        week52_hgst_pric => "52wk_hgst_pric",
        week52_hgst_pric_dt => "52wk_hgst_pric_dt",
        week52_hgst_pric_pre_rt => "52wk_hgst_pric_pre_rt",
        week52_lwst_pric => "52wk_lwst_pric",
        week52_lwst_pric_dt => "52wk_lwst_pric_dt",
        week52_lwst_pric_pre_rt => "52wk_lwst_pric_pre_rt"
    } {inds_cur_prc_tm => SectorIntradayRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20002 (확인일: 2026-10-12)
request!(
    /// [`ka20002`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20002) 업종별 주가 요청
    Ka20002Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 3자를 넘으면 거부
    /// - `mrkt_tp`·`stex_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        mrkt_tp => (1, &["0", "1", "2"], false),
        inds_cd => (3, &[], false),
        stex_tp => (1, &["1", "2", "3"], false)
    }, {}
);

raw_row!(
    /// [`ka20002`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20002) 업종별 주가 응답 행
    SectorStockRow {
        stk_cd => "stk_cd",
        stk_nm => "stk_nm",
        cur_prc => "cur_prc",
        pred_pre_sig => "pred_pre_sig",
        pred_pre => "pred_pre",
        flu_rt => "flu_rt",
        now_trde_qty => "now_trde_qty",
        sel_bid => "sel_bid",
        buy_bid => "buy_bid",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric"
    }
);

response!(
    /// [`ka20002`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20002) 업종별 주가 응답
    Ka20002Response {} {inds_stkpc => SectorStockRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20003 (확인일: 2026-10-12)
request!(
    /// [`ka20003`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20003) 전체 업종 지수 요청
    Ka20003Request,
    /// `inds_cd`에 허용 목록 밖의 코드를 쓰면 거부
    {
        inds_cd => (3, &["001", "101"], false)
    }, {}
);

raw_row!(
    /// [`ka20003`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20003) 전체 업종 지수 응답 행
    AllSectorIndexRow {
        stk_cd => "stk_cd",
        stk_nm => "stk_nm",
        cur_prc => "cur_prc",
        pre_sig => "pre_sig",
        pred_pre => "pred_pre",
        flu_rt => "flu_rt",
        trde_qty => "trde_qty",
        wght => "wght",
        trde_prica => "trde_prica",
        upl => "upl",
        rising => "rising",
        stdns => "stdns",
        fall => "fall",
        lst => "lst",
        flo_stk_num => "flo_stk_num"
    }
);

response!(
    /// [`ka20003`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20003) 전체 업종 지수 응답
    Ka20003Response {} {all_inds_idex => AllSectorIndexRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20009 (확인일: 2026-10-12)
request!(
    /// [`ka20009`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20009) 일별 업종 현재가 요청
    Ka20009Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 3자를 넘으면 거부
    /// - `mrkt_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        mrkt_tp => (1, &["0", "1", "2"], false),
        inds_cd => (3, &[], false)
    }, {}
);

raw_row!(
    /// [`ka20009`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20009) 일별 업종 현재가 응답 행
    SectorDailyPriceRow {
        dt_n => "dt_n",
        cur_prc_n => "cur_prc_n",
        pred_pre_sig_n => "pred_pre_sig_n",
        pred_pre_n => "pred_pre_n",
        flu_rt_n => "flu_rt_n",
        acc_trde_qty_n => "acc_trde_qty_n"
    }
);

response!(
    /// [`ka20009`](https://openapi.kiwoom.com/guide/apiGuideContents/04/ka20009) 일별 업종 현재가 응답
    Ka20009Response {
        cur_prc => "cur_prc",
        pred_pre_sig => "pred_pre_sig",
        pred_pre => "pred_pre",
        flu_rt => "flu_rt",
        trde_qty => "trde_qty",
        trde_prica => "trde_prica",
        trde_frmatn_stk_num => "trde_frmatn_stk_num",
        trde_frmatn_rt => "trde_frmatn_rt",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        upl => "upl",
        rising => "rising",
        stdns => "stdns",
        fall => "fall",
        lst => "lst",
        week52_hgst_pric => "52wk_hgst_pric",
        week52_hgst_pric_dt => "52wk_hgst_pric_dt",
        week52_hgst_pric_pre_rt => "52wk_hgst_pric_pre_rt",
        week52_lwst_pric => "52wk_lwst_pric",
        week52_lwst_pric_dt => "52wk_lwst_pric_dt",
        week52_lwst_pric_pre_rt => "52wk_lwst_pric_pre_rt"
    } {inds_cur_prc_daly_rept => SectorDailyPriceRow}
);
