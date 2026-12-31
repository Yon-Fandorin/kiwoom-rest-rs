//! ETF 수익률·종목 정보·체결 추이 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{code, digits};
use crate::{ClientError, symbols::validate_stock_code};

stock_request!(
    /// [`ka40002`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40002) ETF 종목 정보 요청
    Ka40002Request
);

fields!(
    /// [`ka40002`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40002) ETF 종목 정보 응답
    Ka40002Response {
        stk_nm,
        etfobjt_idex_nm,
        wonju_pric,
        etftxon_type,
        etntxon_type
    }
);

stock_request!(
    /// [`ka40003`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40003) ETF 일별 추이 요청
    Ka40003Request
);

fields!(
    /// [`ka40003`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40003) ETF 일별 추이 응답 행
    Ka40003Row {
        cntr_dt,
        cur_prc,
        pre_sig,
        pred_pre,
        pre_rt,
        trde_qty,
        nav,
        acc_trde_prica,
        navidex_dispty_rt,
        navetfdispty_rt,
        trace_eor_rt,
        trace_cur_prc,
        trace_pred_pre,
        trace_pre_sig
    }
);

response!(
    /// [`ka40003`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40003) ETF 일별 추이 응답
    Ka40003Response {} etfdaly_trnsn:Ka40003Row
);

stock_request!(
    /// [`ka40006`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40006) ETF 시간대별 추이 요청
    Ka40006Request
);

fields!(
    /// [`ka40006`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40006) ETF 시간대별 추이 응답 행
    Ka40006Row {
        tm,
        close_pric,
        pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        nav,
        trde_prica,
        navidex,
        navetf,
        trace,
        trace_idex,
        trace_idex_pred_pre,
        trace_idex_pred_pre_sig
    }
);

response!(
    /// [`ka40006`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40006) ETF 시간대별 추이 응답
    Ka40006Response {stk_nm,etfobjt_idex_nm,wonju_pric,etftxon_type,etntxon_type} etftisl_trnsn:Ka40006Row
);

stock_request!(
    /// [`ka40007`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40007) ETF 시간대별 체결 내역 요청
    Ka40007Request
);

fields!(
    /// [`ka40007`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40007) ETF 시간대별 체결 내역 응답 행
    Ka40007Row {
        cntr_tm,
        cur_prc,
        pre_sig,
        pred_pre,
        trde_qty,
        stex_tp
    }
);

response!(
    /// [`ka40007`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40007) ETF 시간대별 체결 내역 응답
    Ka40007Response {
        stk_cls,
        stk_nm,
        etfobjt_idex_nm,
        etfobjt_idex_cd,
        objt_idex_pre_rt,
        wonju_pric
    } etftisl_cntr_array:Ka40007Row
);

stock_request!(
    /// [`ka40008`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40008) ETF 일자별 체결 내역 요청
    Ka40008Request
);

fields!(
    /// [`ka40008`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40008) ETF 일자별 체결 내역 응답 행
    Ka40008Row {
        dt,
        cur_prc_n,
        pre_sig_n,
        pred_pre_n,
        acc_trde_qty,
        for_netprps_qty,
        orgn_netprps_qty
    }
);

response!(
    /// [`ka40008`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40008) ETF 일자별 체결 내역 응답
    Ka40008Response {cntr_tm,cur_prc,pre_sig,pred_pre,trde_qty} etfnetprps_qty_array:Ka40008Row
);

stock_request!(
    /// [`ka40009`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40009) ETF 시간대별 순자산가치 요청
    Ka40009Request
);

fields!(
    /// [`ka40009`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40009) ETF 시간대별 순자산가치 응답 행
    /// 가이드에서 여러 NAV 필드를 검토 중으로 표시해 실제 제공 여부는 미확인
    Ka40009Row {
        nav,
        navpred_pre,
        navflu_rt,
        trace_eor_rt,
        dispty_rt,
        stkcnt,
        base_pric,
        for_rmnd_qty,
        repl_pric,
        conv_pric,
        drstk,
        wonju_pric
    }
);

response!(
    /// [`ka40009`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40009) ETF 시간대별 순자산가치 응답
    Ka40009Response {} etfnavarray:Ka40009Row
);

stock_request!(
    /// [`ka40010`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40010) ETF 시간대별 수급 현황 요청
    Ka40010Request
);

fields!(
    /// [`ka40010`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40010) ETF 시간대별 수급 현황 응답 행
    Ka40010Row {
        cur_prc,
        pre_sig,
        pred_pre,
        trde_qty,
        for_netprps
    }
);

response!(
    /// [`ka40010`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40010) ETF 시간대별 수급 현황 응답
    Ka40010Response {} etftisl_trnsn:Ka40010Row
);

request!(
    /// [`ka40001`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40001) ETF 수익률 요청
    Ka40001Request {
        stk_cd: String,
        etfobjt_idex_cd: String,
        dt: String
    }
    /// 종목코드가 공백뿐이거나 6자가 아니거나 대상 지수 코드가 ASCII 숫자 3자리가 아니거나 `dt`가 0~3 이외의 코드이면 거부
    r {
        validate_stock_code(&r.stk_cd)?;
        digits(&r.etfobjt_idex_cd, 3)?;
        if r.etfobjt_idex_cd.len() != 3 {
            return Err(ClientError::InvalidRequest(
                "ETF index code must be three digits"
            ));
        }
        code(&r.dt, &["0", "1", "2", "3"])?;
    }
);

fields!(
    /// [`ka40001`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40001) ETF 수익률 응답 행
    Ka40001Row {
        etfprft_rt,
        cntr_prft_rt,
        for_netprps_qty,
        orgn_netprps_qty
    }
);

response!(
    /// [`ka40001`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40001) ETF 수익률 응답
    Ka40001Response {} etfprft_rt_lst:Ka40001Row
);

request!(
    /// [`ka40004`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40004) ETF 전체 시세 요청
    Ka40004Request {
        txon_type: String,
        navpre: String,
        mngmcomp: String,
        txon_yn: String,
        trace_idex: String,
        stex_tp: String
    }
    /// 운용사 코드가 ASCII 숫자 4자리가 아니거나 과세·NAV·추적 지수·거래소 구분이 허용 목록에 없으면 거부
    r {
        code(&r.txon_type, &["0", "1", "2", "3", "4", "5"])?;
        code(&r.navpre, &["0", "1", "2"])?;
        digits(&r.mngmcomp, 4)?;
        if r.mngmcomp.len() != 4 {
            return Err(ClientError::InvalidRequest(
                "manager code must be four digits"
            ));
        }
        code(&r.txon_yn, &["0", "1", "2"])?;
        code(&r.trace_idex, &["0"])?;
        code(&r.stex_tp, &["1", "2", "3"])?;
    }
);

fields!(
    /// [`ka40004`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40004) ETF 전체 시세 응답 행
    /// `trde_prica`는 백만 원 단위이며 `pred_dvida`만으로 계좌의 세후 배당 수령액을 확정할 수 없음
    Ka40004Row {
        stk_cd,
        stk_cls,
        stk_nm,
        close_pric,
        pre_sig,
        pred_pre,
        pre_rt,
        trde_qty,
        trde_prica,
        nav,
        trace_eor_rt,
        txbs,
        dvid_bf_base,
        pred_dvida,
        trace_idex_nm,
        drng,
        trace_idex_cd,
        trace_idex,
        trace_flu_rt
    }
);

response!(
    /// [`ka40004`](https://openapi.kiwoom.com/guide/apiGuideContents/10/ka40004) ETF 전체 시세 응답
    Ka40004Response {} etfall_mrpr:Ka40004Row
);
