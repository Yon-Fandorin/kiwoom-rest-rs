//! ELW 지표·순위·잔량 조회 계약

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::validation::{code, digits, stock};
use crate::{ClientError, dates::BrokerDate, symbols::validate_stock_code};

stock_request!(
    /// [`ka10048`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka10048) ELW 일별 민감도 지표 요청
    Ka10048Request
);

fields!(
    /// [`ka10048`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka10048) ELW 일별 민감도 지표 응답 행
    Ka10048Row {
        dt,
        iv,
        delta,
        gam,
        theta,
        vega,
        law,
        lp
    }
);

response!(
    /// [`ka10048`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka10048) ELW 일별 민감도 지표 응답
    Ka10048Response {} elwdaly_snst_ix:Ka10048Row
);

stock_request!(
    /// [`ka10050`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka10050) ELW 민감도 지표 요청
    Ka10050Request
);

fields!(
    /// [`ka10050`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka10050) ELW 민감도 지표 응답 행
    Ka10050Row {
        cntr_tm,
        cur_prc,
        elwtheory_pric,
        iv,
        delta,
        gam,
        theta,
        vega,
        law,
        lp
    }
);

response!(
    /// [`ka10050`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka10050) ELW 민감도 지표 응답
    Ka10050Response {} elwsnst_ix_array:Ka10050Row
);

stock_request!(
    /// [`ka30011`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30011) ELW 근접률 요청
    Ka30011Request
);

fields!(
    /// [`ka30011`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30011) ELW 근접률 응답 행
    Ka30011Row {
        stk_cd,
        stk_nm,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        acc_trde_qty,
        alacc_rt
    }
);

response!(
    /// [`ka30011`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30011) ELW 근접률 응답
    Ka30011Response {} elwalacc_rt:Ka30011Row
);

stock_request!(
    /// [`ka30012`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30012) ELW 종목 상세 정보 요청
    Ka30012Request
);

fields!(
    /// [`ka30012`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30012) ELW 종목 상세 정보 응답
    Ka30012Response {
        aset_cd,
        cur_prc,
        pred_pre_sig,
        pred_pre,
        flu_rt,
        lpmmcm_nm,
        lpmmcm_nm_1,
        lpmmcm_nm_2,
        elwrght_cntn,
        elwexpr_evlt_pric,
        elwtheory_pric,
        dispty_rt,
        elwinnr_vltl,
        exp_rght_pric,
        elwpl_qutr_rt,
        elwexec_pric,
        elwcnvt_rt,
        elwcmpn_rt,
        elwpric_rising_part_rt,
        elwrght_type,
        elwsrvive_dys,
        stkcnt,
        elwlpord_pos,
        lpposs_rt,
        lprmnd_qty,
        elwspread,
        elwprty,
        elwgear,
        elwflo_dt,
        elwfin_trde_dt,
        expr_dt,
        exec_dt,
        lpsuply_end_dt,
        elwpay_dt,
        elwinvt_ix_comput,
        elwpay_agnt,
        elwappr_way,
        elwrght_exec_way,
        elwpblicte_orgn,
        dcsn_pay_amt,
        kobarr,
        iv,
        clsprd_end_elwocr,
        bsis_aset_1,
        bsis_aset_comp_rt_1,
        bsis_aset_2,
        bsis_aset_comp_rt_2,
        bsis_aset_3,
        bsis_aset_comp_rt_3,
        bsis_aset_4,
        bsis_aset_comp_rt_4,
        bsis_aset_5,
        bsis_aset_comp_rt_5,
        fr_dt,
        to_dt,
        fr_tm,
        evlt_end_tm,
        evlt_pric,
        evlt_fnsh_yn,
        all_hgst_pric,
        all_lwst_pric,
        imaf_hgst_pric,
        imaf_lwst_pric,
        sndhalf_mrkt_hgst_pric,
        sndhalf_mrkt_lwst_pric
    }
);

request!(
    /// [`ka30001`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30001) ELW 가격 급등락 요청
    Ka30001Request {
        flu_tp: String,
        tm_tp: String,
        tm: String,
        trde_qty_tp: String,
        isscomp_cd: String,
        bsis_aset_cd: String,
        rght_tp: String,
        lpcd: String,
        trde_end_elwskip: String
    }
    /// - 등락·시간 단위·거래량·권리·거래 종료 코드가 잘못됐거나 시간이 ASCII 숫자 한두 자리로 나타낸 1~99가 아니면 거부
    /// - 발행사·기초자산·LP 코드가 ASCII 숫자 1~12자리가 아니어도 거부
    r {
        code(&r.flu_tp, &["1", "2"])?;
        elapsed_time(&r.tm_tp, &r.tm)?;
        code(
            &r.trde_qty_tp,
            &["0", "10", "50", "100", "300", "500", "1000"]
        )?;
        digits(&r.isscomp_cd, 12)?;
        digits(&r.bsis_aset_cd, 12)?;
        digits(&r.lpcd, 12)?;
        code(
            &r.rght_tp,
            &["000", "001", "002", "003", "004", "005", "006", "007"]
        )?;
        code(&r.trde_end_elwskip, &["0", "1"])?;
    }
);

time_range!(1, 99, INVALID_MINUTES => "minutes outside ", INVALID_DAYS => "days outside ");

fn elapsed_time(unit: &str, time: &str) -> Result<(), ClientError> {
    let message = match unit {
        "1" => INVALID_MINUTES,
        "2" => INVALID_DAYS,
        _ => return Err(ClientError::InvalidRequest("undocumented code")),
    };
    digits(time, 2)?;
    if !matches!(time.parse::<u8>(), Ok(MIN_TIME..=MAX_TIME)) {
        return Err(ClientError::InvalidRequest(message));
    }
    Ok(())
}

fields!(
    /// [`ka30001`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30001) ELW 가격 급등락 응답 행
    Ka30001Row {
        stk_cd,
        rank,
        stk_nm,
        pre_sig,
        pred_pre,
        trde_end_elwbase_pric,
        cur_prc,
        base_pre,
        trde_qty,
        jmp_rt
    }
);

response!(
    /// [`ka30001`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30001) ELW 가격 급등락 응답
    Ka30001Response {base_pric_tm} elwpric_jmpflu:Ka30001Row
);

request!(
    /// [`ka30002`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30002) 거래원별 ELW 순매매 상위 종목 요청
    Ka30002Request {
        isscomp_cd: String,
        trde_qty_tp: String,
        trde_tp: String,
        dt: String,
        trde_end_elwskip: String
    }
    /// 발행사 코드가 ASCII 숫자 3자리가 아니거나 거래량·거래·기간·거래 종료 구분이 허용 목록에 없으면 거부
    r {
        digits(&r.isscomp_cd, 3)?;
        if r.isscomp_cd.len() != 3 {
            return Err(ClientError::InvalidRequest(
                "issuer code must be three digits"
            ));
        }
        code(
            &r.trde_qty_tp,
            &["0", "5", "10", "50", "100", "500", "1000"]
        )?;
        code(&r.trde_tp, &["1", "2"])?;
        code(&r.dt, &["1", "5", "10", "40", "60"])?;
        code(&r.trde_end_elwskip, &["0", "1"])?;
    }
);

fields!(
    /// [`ka30002`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30002) 거래원별 ELW 순매매 상위 종목 응답 행
    Ka30002Row {
        stk_cd,
        stk_nm,
        stkpc_flu,
        flu_rt,
        trde_qty,
        netprps,
        buy_trde_qty,
        sel_trde_qty
    }
);

response!(
    /// [`ka30002`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30002) 거래원별 ELW 순매매 상위 종목 응답
    Ka30002Response {} trde_ori_elwnettrde_upper:Ka30002Row
);

request!(
    /// [`ka30003`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30003) ELW 유동성 공급자의 일별 보유 추이 요청
    /// `bsis_aset_cd`의 길이 열은 12이나 설명의 ELW 종목코드에 따라 ASCII 영숫자 6자 사용
    Ka30003Request {
        bsis_aset_cd: String,
        base_dt: BrokerDate
    }
    /// 기초자산 코드가 ASCII 영숫자 6자가 아니면 거부
    r {
        stock(&r.bsis_aset_cd)?;
    }
);

fields!(
    /// [`ka30003`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30003) ELW 유동성 공급자의 일별 보유 추이 응답 행
    Ka30003Row {
        dt,
        cur_prc,
        pre_tp,
        pred_pre,
        flu_rt,
        trde_qty,
        trde_prica,
        chg_qty,
        lprmnd_qty,
        wght
    }
);

response!(
    /// [`ka30003`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30003) ELW 유동성 공급자의 일별 보유 추이 응답
    Ka30003Response {} elwlpposs_daly_trnsn:Ka30003Row
);

request!(
    /// [`ka30004`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30004) ELW 괴리율 요청
    Ka30004Request {
        isscomp_cd: String,
        bsis_aset_cd: String,
        rght_tp: String,
        lpcd: String,
        trde_end_elwskip: String
    }
    /// - 권리 구분이나 거래 종료 제외 코드가 허용 목록에 없으면 거부
    /// - 발행사·기초자산·LP 코드가 ASCII 숫자 1~12자리가 아니어도 거부
    r {
        digits(&r.isscomp_cd, 12)?;
        digits(&r.bsis_aset_cd, 12)?;
        digits(&r.lpcd, 12)?;
        code(
            &r.rght_tp,
            &["000", "001", "002", "003", "004", "005", "006", "007"]
        )?;
        code(&r.trde_end_elwskip, &["0", "1"])?;
    }
);

fields!(
    /// [`ka30004`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30004) ELW 괴리율 응답 행
    Ka30004Row {
        stk_cd,
        isscomp_nm,
        sqnc,
        base_aset_nm,
        rght_tp,
        dispty_rt,
        basis,
        srvive_dys,
        theory_pric,
        cur_prc,
        pre_tp,
        pred_pre,
        flu_rt,
        trde_qty,
        stk_nm
    }
);

response!(
    /// [`ka30004`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30004) ELW 괴리율 응답
    Ka30004Response {} elwdispty_rt:Ka30004Row
);

request!(
    /// [`ka30005`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30005) ELW 조건검색 요청
    Ka30005Request {
        isscomp_cd: String,
        bsis_aset_cd: String,
        rght_tp: String,
        lpcd: String,
        sort_tp: String
    }
    /// - 발행사 코드가 ASCII 숫자 12자리가 아니거나 권리·정렬 구분이 0~7 이외의 코드이면 거부
    /// - 기초자산·LP 코드는 ASCII 숫자 1~11자리 또는 `000000000000` 이외의 값이면 거부
    r {
        digits(&r.isscomp_cd, 12)?;
        if r.isscomp_cd.len() != 12 {
            return Err(ClientError::InvalidRequest(
                "issuer code must be twelve digits"
            ));
        }
        asset_or_lp_code(&r.bsis_aset_cd)?;
        asset_or_lp_code(&r.lpcd)?;
        code(&r.rght_tp, &["0", "1", "2", "3", "4", "5", "6", "7"])?;
        code(&r.sort_tp, &["0", "1", "2", "3", "4", "5", "6", "7"])?;
    }
);

fn asset_or_lp_code(value: &str) -> Result<(), ClientError> {
    const ALL: &str = "000000000000";
    digits(value, ALL.len())?;
    if value.len() == ALL.len() && value != ALL {
        return Err(ClientError::InvalidRequest(
            "only the all-assets or all-LPs code may have twelve digits",
        ));
    }
    Ok(())
}

fields!(
    /// [`ka30005`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30005) ELW 조건검색 응답 행
    Ka30005Row {
        stk_cd,
        isscomp_nm,
        sqnc,
        base_aset_nm,
        rght_tp,
        expr_dt,
        cur_prc,
        pre_tp,
        pred_pre,
        flu_rt,
        trde_qty,
        trde_qty_pre,
        trde_prica,
        pred_trde_qty,
        sel_bid,
        buy_bid,
        prty,
        gear_rt,
        pl_qutr_rt,
        cfp,
        theory_pric,
        innr_vltl,
        delta,
        lvrg,
        exec_pric,
        cnvt_rt,
        lpposs_rt,
        pl_qutr_pt,
        fin_trde_dt,
        flo_dt,
        lpinitlast_suply_dt,
        stk_nm,
        srvive_dys,
        dispty_rt,
        lpmmcm_nm,
        lpmmcm_nm_1,
        lpmmcm_nm_2,
        xraymont_cntr_qty_arng_trde_tp,
        xraymont_cntr_qty_profa_100tp
    }
);

response!(
    /// [`ka30005`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30005) ELW 조건검색 응답
    Ka30005Response {} elwcnd_qry:Ka30005Row
);

request!(
    /// [`ka30009`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30009) ELW 등락률 순위 요청
    Ka30009Request {
        sort_tp: String,
        rght_tp: String,
        trde_end_skip: String
    }
    /// 정렬·권리·거래 종료 구분이 허용 목록에 없으면 거부
    r {
        code(&r.sort_tp, &["1", "2", "3", "4"])?;
        code(
            &r.rght_tp,
            &["000", "001", "002", "003", "004", "006", "007"]
        )?;
        code(&r.trde_end_skip, &["0", "1"])?;
    }
);

fields!(
    /// [`ka30009`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30009) ELW 등락률 순위 응답 행
    Ka30009Row {
        rank,
        stk_cd,
        stk_nm,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        sel_req,
        buy_req,
        trde_qty,
        trde_prica
    }
);

response!(
    /// [`ka30009`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30009) ELW 등락률 순위 응답
    Ka30009Response {} elwflu_rt_rank:Ka30009Row
);

request!(
    /// [`ka30010`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30010) ELW 잔량 순위 요청
    Ka30010Request {
        sort_tp: String,
        rght_tp: String,
        trde_end_skip: String
    }
    /// 정렬·권리·거래 종료 구분이 허용 목록에 없으면 거부
    r {
        code(&r.sort_tp, &["1", "2"])?;
        code(
            &r.rght_tp,
            &["000", "001", "002", "003", "004", "006", "007"]
        )?;
        code(&r.trde_end_skip, &["0", "1"])?;
    }
);

fields!(
    /// [`ka30010`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30010) ELW 잔량 순위 응답 행
    Ka30010Row {
        stk_cd,
        rank,
        stk_nm,
        cur_prc,
        pre_sig,
        pred_pre,
        flu_rt,
        trde_qty,
        sel_req,
        buy_req,
        netprps_req,
        trde_prica
    }
);

response!(
    /// [`ka30010`](https://openapi.kiwoom.com/guide/apiGuideContents/06/ka30010) ELW 잔량 순위 응답
    Ka30010Response {} elwreq_rank:Ka30010Row
);
