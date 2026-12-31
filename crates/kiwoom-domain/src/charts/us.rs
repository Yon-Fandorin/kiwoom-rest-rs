//! 미국주식 차트 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::check_field;
use crate::ClientError;

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06010 (확인일: 2026-10-12)
request!(
    /// [`usa06010`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06010) 미국 주식 틱 차트 요청
    Usa06010Request,
    /// - `stk_cd`가 비었거나 공백뿐이면 거부
    /// - `stex_tp`·`tic_scope`·`upd_stkpc_tp`·`exrt_appl_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stex_tp => (0, &["NA", "ND", "NY"], false),
        stk_cd => (0, &[], false)
    }, {
        tic_scope => (0, &["1", "3", "5", "10", "20", "30", "60", "120"], false),
        upd_stkpc_tp => (0, &["0", "1"], false),
        exrt_appl_tp => (0, &["0", "1"], false)
    }
);

raw_row!(
    /// 미국 주식 틱·분봉 차트 응답 행
    ///
    /// * [`usa06010`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06010) 미국 주식 틱 차트
    /// * [`usa06011`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06011) 미국 주식 분봉 차트
    UsIntradayRow {
        cur_prc => "cur_prc",
        trde_qty => "trde_qty",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        cntr_tm => "cntr_tm",
        bus_dt => "bus_dt",
        upd_stkpc_tp => "upd_stkpc_tp",
        upd_rt => "upd_rt"
    }
);

response!(
    /// [`usa06010`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06010) 미국 주식 틱 차트 응답
    Usa06010Response {} {result_list => UsIntradayRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06011 (확인일: 2026-10-12)
request!(
    /// [`usa06011`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06011) 미국 주식 분봉 차트 요청
    Usa06011Request,
    /// - `strt_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stex_tp`·`tic_scope`·`upd_stkpc_tp`·`exrt_appl_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stex_tp => (0, &["NA", "ND", "NY"], false)
    }, {
        stk_cd => (0, &[], false),
        strt_dt => (0, &[], true),
        tic_scope => (0, &["1", "3", "5", "10", "15", "30", "40", "60", "120"], false),
        upd_stkpc_tp => (0, &["0", "1"], false),
        exrt_appl_tp => (0, &["0", "1"], false)
    }
);

response!(
    /// [`usa06011`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06011) 미국 주식 분봉 차트 응답
    Usa06011Response {} {result_list => UsIntradayRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06012 (확인일: 2026-10-12)
request!(
    /// [`usa06012`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06012) 미국 주식 일봉 차트 요청
    Usa06012Request,
    /// - `strt_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stex_tp`·`upd_stkpc_tp`·`exrt_appl_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stex_tp => (0, &["NA", "ND", "NY"], false)
    }, {
        stk_cd => (0, &[], false),
        strt_dt => (0, &[], true),
        upd_stkpc_tp => (0, &["0", "1"], false),
        exrt_appl_tp => (0, &["0", "1"], false)
    }
);

raw_row!(
    /// [`usa06012`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06012) 미국 주식 일봉 차트 응답 행
    UsDailyRow {
        cur_prc => "cur_prc",
        pred_pre => "pred_pre",
        flu_rt => "flu_rt",
        acc_trde_qty => "acc_trde_qty",
        acc_trde_prica => "acc_trde_prica",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        dt => "dt",
        upd_stkpc_tp => "upd_stkpc_tp",
        upd_rt => "upd_rt",
        bus_dt => "bus_dt"
    }
);

response!(
    /// [`usa06012`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06012) 미국 주식 일봉 차트 응답
    Usa06012Response {} {result_list => UsDailyRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06013 (확인일: 2026-10-12)
request!(
    /// [`usa06013`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06013) 미국 주식 주봉 차트 요청
    Usa06013Request,
    /// - `strt_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stex_tp`·`upd_stkpc_tp`·`exrt_appl_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stex_tp => (0, &["NA", "ND", "NY"], false)
    }, {
        stk_cd => (0, &[], false),
        strt_dt => (0, &[], true),
        upd_stkpc_tp => (0, &["0", "1"], false),
        exrt_appl_tp => (0, &["0", "1"], false)
    }
);

raw_row!(
    /// 미국 주식 주봉·월봉·연봉·분기 차트 응답 행
    ///
    /// * [`usa06013`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06013) 미국 주식 주봉 차트
    /// * [`usa06014`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06014) 미국 주식 월봉 차트
    /// * [`usa06015`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06015) 미국 주식 연봉 차트
    /// * [`usa06016`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06016) 미국 주식 분기 차트
    UsPeriodRow {
        cur_prc => "cur_prc",
        acc_trde_qty => "acc_trde_qty",
        acc_trde_prica => "acc_trde_prica",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        dt => "dt",
        upd_stkpc_tp => "upd_stkpc_tp",
        upd_rt => "upd_rt",
        bus_dt => "bus_dt"
    }
);

response!(
    /// [`usa06013`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06013) 미국 주식 주봉 차트 응답
    Usa06013Response {} {result_list => UsPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06014 (확인일: 2026-10-12)
request!(
    /// [`usa06014`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06014) 미국 주식 월봉 차트 요청
    Usa06014Request,
    /// - `strt_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stex_tp`·`upd_stkpc_tp`·`exrt_appl_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stex_tp => (0, &["NA", "ND", "NY"], false)
    }, {
        stk_cd => (0, &[], false),
        strt_dt => (0, &[], true),
        upd_stkpc_tp => (0, &["0", "1"], false),
        exrt_appl_tp => (0, &["0", "1"], false)
    }
);

response!(
    /// [`usa06014`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06014) 미국 주식 월봉 차트 응답
    Usa06014Response {} {result_list => UsPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06015 (확인일: 2026-10-12)
request!(
    /// [`usa06015`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06015) 미국 주식 연봉 차트 요청
    Usa06015Request,
    /// - `strt_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stex_tp`·`upd_stkpc_tp`·`exrt_appl_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stex_tp => (0, &["NA", "ND", "NY"], false)
    }, {
        stk_cd => (0, &[], false),
        strt_dt => (0, &[], true),
        upd_stkpc_tp => (0, &["0", "1"], false),
        exrt_appl_tp => (0, &["0", "1"], false)
    }
);

response!(
    /// [`usa06015`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06015) 미국 주식 연봉 차트 응답
    Usa06015Response {} {result_list => UsPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06016 (확인일: 2026-10-12)
request!(
    /// [`usa06016`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06016) 미국 주식 분기 차트 요청
    Usa06016Request,
    /// - `strt_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stex_tp`·`upd_stkpc_tp`·`exrt_appl_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stex_tp => (0, &["NA", "ND", "NY"], false)
    }, {
        stk_cd => (0, &[], false),
        strt_dt => (0, &[], true),
        upd_stkpc_tp => (0, &["0", "1"], false),
        exrt_appl_tp => (0, &["0", "1"], false)
    }
);

response!(
    /// [`usa06016`](https://openapi.kiwoom.com/guide/apiGuideContents/36/usa06016) 미국 주식 분기 차트 응답
    Usa06016Response {} {result_list => UsPeriodRow}
);
