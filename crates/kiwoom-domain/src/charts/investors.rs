//! 종목별 투자자·기관 매매 차트 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::check_field;
use crate::ClientError;

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10060 (확인일: 2026-10-12)
request!(
    /// [`ka10060`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10060) 종목별 투자자·기관 매매 차트 요청
    Ka10060Request,
    /// - `dt`가 유효한 `YYYYMMDD` 날짜가 아니면 거부
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `amt_qty_tp`·`trde_tp`·`unit_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        dt => (8, &[], true),
        stk_cd => (20, &[], false),
        amt_qty_tp => (1, &["1", "2"], false),
        trde_tp => (1, &["0", "1", "2"], false),
        unit_tp => (4, &["1000", "1"], false)
    }, {}
);

raw_row!(
    /// [`ka10060`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10060) 종목별 투자자·기관 매매 차트 응답 행
    /// `acc_trde_qty`는 주 단위 누적 거래량이며 누적 거래대금은 `acc_trde_prica`
    InvestorDailyRow {
        dt => "dt",
        cur_prc => "cur_prc",
        pred_pre => "pred_pre",
        acc_trde_prica => "acc_trde_prica",
        acc_trde_qty => "acc_trde_qty",
        ind_invsr => "ind_invsr",
        frgnr_invsr => "frgnr_invsr",
        orgn => "orgn",
        fnnc_invt => "fnnc_invt",
        insrnc => "insrnc",
        invtrt => "invtrt",
        etc_fnnc => "etc_fnnc",
        bank => "bank",
        penfnd_etc => "penfnd_etc",
        samo_fund => "samo_fund",
        natn => "natn",
        etc_corp => "etc_corp",
        natfor => "natfor"
    }
);

response!(
    /// [`ka10060`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10060) 종목별 투자자·기관 매매 차트 응답
    Ka10060Response {} {stk_invsr_orgn_chart => InvestorDailyRow}
);

// 출처: https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10064 (확인일: 2026-10-12)
request!(
    /// [`ka10064`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10064) 투자자별 장중 매매 차트 요청
    Ka10064Request,
    /// - `stk_cd`가 비었거나 공백뿐이거나 20자를 넘으면 거부
    /// - `mrkt_tp`·`amt_qty_tp`·`trde_tp` 중 허용 목록에 없는 코드가 있으면 거부
    {
        mrkt_tp => (3, &["000", "001", "101"], false),
        amt_qty_tp => (1, &["1", "2"], false),
        trde_tp => (1, &["0", "1", "2"], false),
        stk_cd => (20, &[], false)
    }, {}
);

raw_row!(
    /// [`ka10064`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10064) 투자자별 장중 매매 차트 응답 행
    InvestorIntradayRow {
        tm => "tm",
        frgnr_invsr => "frgnr_invsr",
        orgn => "orgn",
        invtrt => "invtrt",
        insrnc => "insrnc",
        bank => "bank",
        penfnd_etc => "penfnd_etc",
        etc_corp => "etc_corp",
        natn => "natn"
    }
);

response!(
    /// [`ka10064`](https://openapi.kiwoom.com/guide/apiGuideContents/07/ka10064) 투자자별 장중 매매 차트 응답
    Ka10064Response {} {opmr_invsr_trde_chart => InvestorIntradayRow}
);
