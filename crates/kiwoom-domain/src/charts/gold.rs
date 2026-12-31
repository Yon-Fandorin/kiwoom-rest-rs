//! 금현물 차트 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::check_field;
use crate::{ClientError, symbols::GOLD_SYMBOLS};

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50079 (확인일: 2026-10-12)
request!(
    /// [`ka50079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50079) 금현물 틱 차트 요청
    Ka50079Request,
    /// `stk_cd`·`tic_scope`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, GOLD_SYMBOLS, false),
        tic_scope => (2, &["1", "3", "5", "10", "30"], false),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

raw_row!(
    /// [`ka50079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50079) 금현물 틱 차트 응답 행
    GoldTickRow {
        cur_prc => "cur_prc",
        pred_pre => "pred_pre",
        trde_qty => "trde_qty",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        cntr_tm => "cntr_tm",
        dt => "dt",
        pred_pre_sig => "pred_pre_sig"
    }
);

response!(
    /// [`ka50079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50079) 금현물 틱 차트 응답
    Ka50079Response {} {gds_tic_chart_qry => GoldTickRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50080 (확인일: 2026-10-12)
request!(
    /// [`ka50080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50080) 금현물 분봉 차트 요청
    Ka50080Request,
    /// `stk_cd`·`tic_scope`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, GOLD_SYMBOLS, false),
        tic_scope => (3, &["1", "3", "5", "10", "15", "30", "45", "60"], false)
    }, {
        upd_stkpc_tp => (1, &["0", "1"], false)
    }
);

raw_row!(
    /// [`ka50080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50080) 금현물 분봉 차트 응답 행
    GoldMinuteRow {
        cur_prc => "cur_prc",
        pred_pre => "pred_pre",
        acc_trde_qty => "acc_trde_qty",
        trde_qty => "trde_qty",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        cntr_tm => "cntr_tm",
        dt => "dt",
        pred_pre_sig => "pred_pre_sig"
    }
);

response!(
    /// [`ka50080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50080) 금현물 분봉 차트 응답
    Ka50080Response {} {gds_min_chart_qry => GoldMinuteRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50081 (확인일: 2026-10-12)
request!(
    /// [`ka50081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50081) 금현물 일봉 차트 요청
    Ka50081Request,
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stk_cd`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, GOLD_SYMBOLS, false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

raw_row!(
    /// [`ka50081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50081) 금현물 일봉 차트 응답 행
    GoldDailyRow {
        cur_prc => "cur_prc",
        acc_trde_qty => "acc_trde_qty",
        acc_trde_prica => "acc_trde_prica",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        dt => "dt",
        pred_pre_sig => "pred_pre_sig"
    }
);

response!(
    /// [`ka50081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50081) 금현물 일봉 차트 응답
    Ka50081Response {} {gds_day_chart_qry => GoldDailyRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50082 (확인일: 2026-10-12)
request!(
    /// [`ka50082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50082) 금현물 주봉 차트 요청
    Ka50082Request,
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stk_cd`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, GOLD_SYMBOLS, false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

raw_row!(
    /// 금현물 주봉·월봉 차트 응답 행
    ///
    /// * [`ka50082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50082) 금현물 주봉 차트
    /// * [`ka50083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50083) 금현물 월봉 차트
    GoldPeriodRow {
        cur_prc => "cur_prc",
        acc_trde_qty => "acc_trde_qty",
        acc_trde_prica => "acc_trde_prica",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        dt => "dt"
    }
);

response!(
    /// [`ka50082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50082) 금현물 주봉 차트 응답
    Ka50082Response {} {gds_week_chart_qry => GoldPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50083 (확인일: 2026-10-12)
request!(
    /// [`ka50083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50083) 금현물 월봉 차트 요청
    Ka50083Request,
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stk_cd`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, GOLD_SYMBOLS, false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

response!(
    /// [`ka50083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50083) 금현물 월봉 차트 응답
    Ka50083Response {} {gds_month_chart_qry => GoldPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50091 (확인일: 2026-10-12)
request!(
    /// [`ka50091`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50091) 금현물 당일 틱 차트 요청
    Ka50091Request,
    /// `stk_cd`·`tic_scope` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, GOLD_SYMBOLS, false),
        tic_scope => (2, &["1", "3", "5", "10", "30"], false)
    }, {}
);

raw_row!(
    /// [`ka50091`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50091) 금현물 당일 틱 차트 응답 행
    GoldTickDetailRow {
        cntr_pric => "cntr_pric",
        pred_pre => "pred_pre",
        trde_qty => "trde_qty",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        cntr_tm => "cntr_tm",
        dt => "dt",
        pred_pre_sig => "pred_pre_sig"
    }
);

response!(
    /// [`ka50091`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50091) 금현물 당일 틱 차트 응답
    Ka50091Response {} {gds_tic_chart_qry => GoldTickDetailRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50092 (확인일: 2026-10-12)
request!(
    /// [`ka50092`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50092) 금현물 당일 분봉 차트 요청
    Ka50092Request,
    /// `stk_cd`·`tic_scope` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, GOLD_SYMBOLS, false),
        tic_scope => (2, &["1", "3", "5", "10", "15", "30", "45", "60"], false)
    }, {}
);

raw_row!(
    /// [`ka50092`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50092) 금현물 당일 분봉 차트 응답 행
    GoldMinuteDetailRow {
        cntr_pric => "cntr_pric",
        pred_pre => "pred_pre",
        acc_trde_qty => "acc_trde_qty",
        acc_trde_prica => "acc_trde_prica",
        trde_qty => "trde_qty",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        cntr_tm => "cntr_tm",
        dt => "dt",
        pred_pre_sig => "pred_pre_sig"
    }
);

response!(
    /// [`ka50092`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka50092) 금현물 당일 분봉 차트 응답
    Ka50092Response {} {gds_min_chart_qry => GoldMinuteDetailRow}
);
