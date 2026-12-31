//! 미국 업종 시세 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::check_field;
use crate::ClientError;

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/34/usa23000 (확인일: 2026-10-12)
request!(
    /// [`usa23000`](https://openapi.kiwoom.com/guide/apiGuideContents/34/usa23000) 미국 주식 업종별 기간 수익률 요청
    Usa23000Request,
    /// `stex_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {}, {
        stex_tp => (0, &["0", "1", "2", "3"], false),
        inds_cd => (0, &[], false)
    }
);

raw_row!(
    /// [`usa23000`](https://openapi.kiwoom.com/guide/apiGuideContents/34/usa23000) 미국 주식 업종별 기간 수익률 응답 행
    UsSectorPerformanceRow {
        inds_cd => "inds_cd",
        inds_nm => "inds_nm",
        perf_1d => "perf_1d",
        perf_5d => "perf_5d",
        perf_1m => "perf_1m",
        perf_3m => "perf_3m",
        perf_6m => "perf_6m",
        perf_ytd => "perf_ytd",
        perf_1y => "perf_1y"
    }
);

response!(
    /// [`usa23000`](https://openapi.kiwoom.com/guide/apiGuideContents/34/usa23000) 미국 주식 업종별 기간 수익률 응답
    Usa23000Response {} {result_list => UsSectorPerformanceRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/34/usa23100 (확인일: 2026-10-12)
request!(
    /// [`usa23100`](https://openapi.kiwoom.com/guide/apiGuideContents/34/usa23100) 미국 주식 업종별 등락률 상·하위 종목 요청
    Usa23100Request,
    /// `stex_tp`·`sort_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {}, {
        stex_tp => (0, &["0", "1", "2", "3"], false),
        sort_tp => (0, &["1", "2"], false),
        inds_cd => (0, &[], false)
    }
);

raw_row!(
    /// [`usa23100`](https://openapi.kiwoom.com/guide/apiGuideContents/34/usa23100) 미국 주식 업종별 등락률 상·하위 종목 응답 행
    UsSectorStockRow {
        stex_tp => "stex_tp",
        stk_cd => "stk_cd",
        stk_nm => "stk_nm",
        stk_enm => "stk_enm",
        cur_prc => "cur_prc",
        pred_pre_sig => "pred_pre_sig",
        pred_pre => "pred_pre",
        flu_rt => "flu_rt",
        acc_trde_qty => "acc_trde_qty",
        sel_bid => "sel_bid",
        buy_bid => "buy_bid",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        cntr_tm => "cntr_tm"
    }
);

response!(
    /// [`usa23100`](https://openapi.kiwoom.com/guide/apiGuideContents/34/usa23100) 미국 주식 업종별 등락률 상·하위 종목 응답
    Usa23100Response {} {result_list => UsSectorStockRow}
);
