//! 국내주식 틱·분·일·주·월·년 차트 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::check_field;
use crate::ClientError;

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10079 (확인일: 2026-10-12)
request!(
    /// [`ka10079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10079) 국내 주식 틱 차트 요청
    Ka10079Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `tic_scope`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, &[], false),
        tic_scope => (2, &["1", "3", "5", "10", "30"], false),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

raw_row!(
    /// 국내 주식 틱 차트 응답 행
    ///
    /// * [`ka10079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10079) 국내 주식 틱 차트
    /// * [`ka11079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11079) 국내 주식 정규장 틱 차트
    DomesticTickRow {
        cur_prc => "cur_prc",
        trde_qty => "trde_qty",
        cntr_tm => "cntr_tm",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        pred_pre => "pred_pre",
        pred_pre_sig => "pred_pre_sig",
        upd_stkpc_tp => "upd_stkpc_tp",
        upd_rt => "upd_rt"
    }
);

response!(
    /// [`ka10079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10079) 국내 주식 틱 차트 응답
    Ka10079Response {
        stk_cd => "stk_cd",
        last_tic_cnt => "last_tic_cnt"
    } {stk_tic_chart_qry => DomesticTickRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11079 (확인일: 2026-10-12)
request!(
    /// [`ka11079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11079) 국내 주식 정규장 틱 차트 요청
    Ka11079Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `tic_scope`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, &[], false),
        tic_scope => (2, &["1", "3", "5", "10", "30"], false),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

response!(
    /// [`ka11079`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11079) 국내 주식 정규장 틱 차트 응답
    Ka11079Response {
        stk_cd => "stk_cd",
        last_tic_cnt => "last_tic_cnt"
    } {result_list => DomesticTickRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10080 (확인일: 2026-10-12)
request!(
    /// [`ka10080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10080) 국내 주식 분봉 차트 요청
    Ka10080Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `tic_scope`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, &[], false),
        tic_scope => (2, &["1", "3", "5", "10", "15", "30", "45", "60"], false),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {
        base_dt => (8, &[], true)
    }
);

raw_row!(
    /// 국내 주식 분봉 차트 응답 행
    ///
    /// * [`ka10080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10080) 국내 주식 분봉 차트
    /// * [`ka11080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11080) 국내 주식 정규장 분봉 차트
    DomesticMinuteRow {
        cur_prc => "cur_prc",
        trde_qty => "trde_qty",
        cntr_tm => "cntr_tm",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        acc_trde_qty => "acc_trde_qty",
        pred_pre => "pred_pre",
        pred_pre_sig => "pred_pre_sig",
        upd_stkpc_tp => "upd_stkpc_tp",
        upd_rt => "upd_rt"
    }
);

response!(
    /// [`ka10080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10080) 국내 주식 분봉 차트 응답
    Ka10080Response {
        stk_cd => "stk_cd"
    } {stk_min_pole_chart_qry => DomesticMinuteRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11080 (확인일: 2026-10-12)
request!(
    /// [`ka11080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11080) 국내 주식 정규장 분봉 차트 요청
    Ka11080Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `tic_scope`·`upd_stkpc_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        stk_cd => (20, &[], false),
        tic_scope => (2, &["1", "3", "5", "10", "15", "30", "45", "60"], false),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {
        base_dt => (8, &[], true)
    }
);

response!(
    /// [`ka11080`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11080) 국내 주식 정규장 분봉 차트 응답
    Ka11080Response {
        stk_cd => "stk_cd"
    } {result_list => DomesticMinuteRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10081 (확인일: 2026-10-12)
request!(
    /// [`ka10081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10081) 국내 주식 일봉 차트 요청
    Ka10081Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `upd_stkpc_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        stk_cd => (20, &[], false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

raw_row!(
    /// 국내 주식 일봉·주봉·월봉 차트 응답 행
    ///
    /// * [`ka10081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10081) 국내 주식 일봉 차트
    /// * [`ka10082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10082) 국내 주식 주봉 차트
    /// * [`ka10083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10083) 국내 주식 월봉 차트
    /// * [`ka11081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11081) 국내 주식 정규장 일봉 차트
    /// * [`ka11082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11082) 국내 주식 정규장 주봉 차트
    /// * [`ka11083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11083) 국내 주식 정규장 월봉 차트
    DomesticPeriodRow {
        cur_prc => "cur_prc",
        trde_qty => "trde_qty",
        trde_prica => "trde_prica",
        dt => "dt",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        pred_pre => "pred_pre",
        pred_pre_sig => "pred_pre_sig",
        trde_tern_rt => "trde_tern_rt",
        upd_stkpc_tp => "upd_stkpc_tp",
        upd_rt => "upd_rt"
    }
);

response!(
    /// [`ka10081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10081) 국내 주식 일봉 차트 응답
    Ka10081Response {
        stk_cd => "stk_cd"
    } {stk_dt_pole_chart_qry => DomesticPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10082 (확인일: 2026-10-12)
request!(
    /// [`ka10082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10082) 국내 주식 주봉 차트 요청
    Ka10082Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `upd_stkpc_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        stk_cd => (20, &[], false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

response!(
    /// [`ka10082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10082) 국내 주식 주봉 차트 응답
    Ka10082Response {
        stk_cd => "stk_cd"
    } {stk_stk_pole_chart_qry => DomesticPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10083 (확인일: 2026-10-12)
request!(
    /// [`ka10083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10083) 국내 주식 월봉 차트 요청
    Ka10083Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `upd_stkpc_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        stk_cd => (20, &[], false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

response!(
    /// [`ka10083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10083) 국내 주식 월봉 차트 응답
    Ka10083Response {
        stk_cd => "stk_cd"
    } {stk_mth_pole_chart_qry => DomesticPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11081 (확인일: 2026-10-12)
request!(
    /// [`ka11081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11081) 국내 주식 정규장 일봉 차트 요청
    Ka11081Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `upd_stkpc_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        stk_cd => (20, &[], false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

response!(
    /// [`ka11081`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11081) 국내 주식 정규장 일봉 차트 응답
    Ka11081Response {
        stk_cd => "stk_cd"
    } {result_list => DomesticPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11082 (확인일: 2026-10-12)
request!(
    /// [`ka11082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11082) 국내 주식 정규장 주봉 차트 요청
    Ka11082Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `upd_stkpc_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        stk_cd => (20, &[], false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

response!(
    /// [`ka11082`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11082) 국내 주식 정규장 주봉 차트 응답
    Ka11082Response {
        stk_cd => "stk_cd"
    } {result_list => DomesticPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11083 (확인일: 2026-10-12)
request!(
    /// [`ka11083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11083) 국내 주식 정규장 월봉 차트 요청
    Ka11083Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `upd_stkpc_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        stk_cd => (20, &[], false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

response!(
    /// [`ka11083`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11083) 국내 주식 정규장 월봉 차트 응답
    Ka11083Response {
        stk_cd => "stk_cd"
    } {result_list => DomesticPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10094 (확인일: 2026-10-12)
request!(
    /// [`ka10094`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10094) 국내 주식 연봉 차트 요청
    Ka10094Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `upd_stkpc_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        stk_cd => (20, &[], false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

raw_row!(
    /// 국내 주식 연봉 차트 응답 행
    ///
    /// * [`ka10094`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10094) 국내 주식 연봉 차트
    /// * [`ka11094`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11094) 국내 주식 정규장 연봉 차트
    DomesticYearRow {
        cur_prc => "cur_prc",
        trde_qty => "trde_qty",
        trde_prica => "trde_prica",
        dt => "dt",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        upd_stkpc_tp => "upd_stkpc_tp",
        upd_rt => "upd_rt"
    }
);

response!(
    /// [`ka10094`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10094) 국내 주식 연봉 차트 응답
    Ka10094Response {
        stk_cd => "stk_cd"
    } {stk_yr_pole_chart_qry => DomesticYearRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11094 (확인일: 2026-10-12)
request!(
    /// [`ka11094`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11094) 국내 주식 정규장 연봉 차트 요청
    Ka11094Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `upd_stkpc_tp`에 허용 목록 밖의 코드를 쓰면 거부
    {
        stk_cd => (20, &[], false),
        base_dt => (8, &[], true),
        upd_stkpc_tp => (1, &["0", "1"], false)
    }, {}
);

response!(
    /// [`ka11094`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka11094) 국내 주식 정규장 연봉 차트 응답
    Ka11094Response {
        stk_cd => "stk_cd"
    } {result_list => DomesticYearRow}
);
