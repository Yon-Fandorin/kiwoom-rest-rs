//! 국내 업종 차트 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::check_field;
use crate::ClientError;

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20004 (확인일: 2026-10-12)
request!(
    /// [`ka20004`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20004) 업종 틱 차트 요청
    Ka20004Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 3자를 넘으면 거부
    /// - `tic_scope`에 허용 목록 밖의 코드를 쓰면 거부
    {
        inds_cd => (3, &[], false),
        tic_scope => (2, &["1", "3", "5", "10", "30"], false)
    }, {}
);

raw_row!(
    /// [`ka20004`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20004) 업종 틱 차트 응답 행
    SectorTickRow {
        cur_prc => "cur_prc",
        trde_qty => "trde_qty",
        cntr_tm => "cntr_tm",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        pred_pre => "pred_pre",
        pred_pre_sig => "pred_pre_sig"
    }
);

response!(
    /// [`ka20004`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20004) 업종 틱 차트 응답
    Ka20004Response {
        inds_cd => "inds_cd"
    } {inds_tic_chart_qry => SectorTickRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20005 (확인일: 2026-10-12)
request!(
    /// [`ka20005`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20005) 업종 분봉 차트 요청
    Ka20005Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 3자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `tic_scope`에 허용 목록 밖의 코드를 쓰면 거부
    {
        inds_cd => (3, &[], false),
        tic_scope => (2, &["1", "3", "5", "10", "15", "30", "45", "60"], false)
    }, {
        base_dt => (8, &[], true)
    }
);

raw_row!(
    /// [`ka20005`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20005) 업종 분봉 차트 응답 행
    SectorMinuteRow {
        cur_prc => "cur_prc",
        trde_qty => "trde_qty",
        cntr_tm => "cntr_tm",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        acc_trde_qty => "acc_trde_qty",
        pred_pre => "pred_pre",
        pred_pre_sig => "pred_pre_sig"
    }
);

response!(
    /// [`ka20005`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20005) 업종 분봉 차트 응답
    Ka20005Response {
        inds_cd => "inds_cd"
    } {inds_min_pole_qry => SectorMinuteRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20006 (확인일: 2026-10-12)
request!(
    /// [`ka20006`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20006) 업종 일봉 차트 요청
    Ka20006Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 3자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    {
        inds_cd => (3, &[], false),
        base_dt => (8, &[], true)
    }, {}
);

raw_row!(
    /// 업종 일봉·주봉·월봉·연봉 차트 응답 행
    ///
    /// * [`ka20006`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20006) 업종 일봉 차트
    /// * [`ka20007`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20007) 업종 주봉 차트
    /// * [`ka20008`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20008) 업종 월봉 차트
    /// * [`ka20019`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20019) 업종 연봉 차트
    SectorPeriodRow {
        cur_prc => "cur_prc",
        trde_qty => "trde_qty",
        dt => "dt",
        open_pric => "open_pric",
        high_pric => "high_pric",
        low_pric => "low_pric",
        trde_prica => "trde_prica"
    }
);

response!(
    /// [`ka20006`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20006) 업종 일봉 차트 응답
    Ka20006Response {
        inds_cd => "inds_cd"
    } {inds_dt_pole_qry => SectorPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20007 (확인일: 2026-10-12)
// 문서에 명시된 길이는 inds_cd 8, base_dt 3
// base_dt 길이 3은 문서의 날짜 형식 YYYYMMDD와 모순되므로 적용하지 않음
// 클라이언트는 YYYYMMDD 형식으로 검증
request!(
    /// [`ka20007`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20007) 업종 주봉 차트 요청
    Ka20007Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 8자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    {
        inds_cd => (8, &[], false),
        base_dt => (0, &[], true)
    }, {}
);

response!(
    /// [`ka20007`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20007) 업종 주봉 차트 응답
    Ka20007Response {
        inds_cd => "inds_cd"
    } {inds_stk_pole_qry => SectorPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20008 (확인일: 2026-10-12)
request!(
    /// [`ka20008`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20008) 업종 월봉 차트 요청
    Ka20008Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 3자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    {
        inds_cd => (3, &[], false),
        base_dt => (8, &[], true)
    }, {}
);

response!(
    /// [`ka20008`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20008) 업종 월봉 차트 응답
    Ka20008Response {
        inds_cd => "inds_cd"
    } {inds_mth_pole_qry => SectorPeriodRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20019 (확인일: 2026-10-12)
request!(
    /// [`ka20019`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20019) 업종 연봉 차트 요청
    Ka20019Request,
    /// - `inds_cd`가 비었거나 공백뿐이거나 3자를 넘으면 거부
    /// - `base_dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    {
        inds_cd => (3, &[], false),
        base_dt => (8, &[], true)
    }, {}
);

response!(
    /// [`ka20019`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka20019) 업종 연봉 차트 응답
    Ka20019Response {
        inds_cd => "inds_cd"
    } {inds_yr_pole_qry => SectorPeriodRow}
);
