//! domain의 계약과 검증을 사용하는 market 영역의 REST 호출

use kiwoom_core::{ClientError, Page};
use kiwoom_domain::market::{
    Ka00198Request, Ka00198Response, Ka07020Request, Ka07020Response, Ka07021Request,
    Ka07021Response, Ka10001Request, Ka10001Response, Ka10002Request, Ka10002Response,
    Ka10003Request, Ka10003Response, Ka10004Request, Ka10004Response, Ka10005Request,
    Ka10005Response, Ka10006Request, Ka10006Response, Ka10007Request, Ka10007Response,
    Ka10011Request, Ka10011Response, Ka10013Request, Ka10013Response, Ka10015Request,
    Ka10015Response, Ka10016Request, Ka10016Response, Ka10017Request, Ka10017Response,
    Ka10018Request, Ka10018Response, Ka10019Request, Ka10019Response, Ka10024Request,
    Ka10024Response, Ka10025Request, Ka10025Response, Ka10026Request, Ka10026Response,
    Ka10028Request, Ka10028Response, Ka10043Request, Ka10043Response, Ka10044Request,
    Ka10044Response, Ka10045Request, Ka10045Response, Ka10046Request, Ka10046Response,
    Ka10047Request, Ka10047Response, Ka10052Request, Ka10052Response, Ka10054Request,
    Ka10054Response, Ka10055Request, Ka10055Response, Ka10058Request, Ka10058Response,
    Ka10059Request, Ka10059Response, Ka10061Request, Ka10061Response, Ka10063Request,
    Ka10063Response, Ka10066Request, Ka10066Response, Ka10078Request, Ka10078Response,
    Ka10084Request, Ka10084Response, Ka10086Request, Ka10086Response, Ka10095Request,
    Ka10095Response, Ka10099Request, Ka10099Response, Ka10100Request, Ka10100Response,
    Ka10101Request, Ka10101Response, Ka10102Request, Ka10102Response, Ka10103Request,
    Ka10103Response, Ka50010Request, Ka50010Response, Ka50012Request, Ka50012Response,
    Ka50087Request, Ka50087Response, Ka50100Request, Ka50100Response, Ka50101Request,
    Ka50101Response, Ka90003Request, Ka90003Response, Ka90004Request, Ka90004Response,
    Ka90005Request, Ka90005Response, Ka90006Request, Ka90006Response, Ka90007Request,
    Ka90007Response, Ka90008Request, Ka90008Response, Ka90010Request, Ka90010Response,
    Ka90013Request, Ka90013Response, Kt20016Request, Kt20016Response, Kt20017Request,
    Kt20017Response, Usa10098Request, Usa10098Response, Usa10099Request, Usa10099Response,
    Usa10100Request, Usa10100Response, Usa10101Request, Usa10101Response, Usa10102Request,
    Usa10102Response, Usa10103Request, Usa10103Response, Usa10104Request, Usa10104Response,
    Usa10105Request, Usa10105Response, Usa20100Request, Usa20100Response, Usa20101Request,
    Usa20101Response, Usa20150Request, Usa20150Response, Usa20151Request, Usa20151Response,
    Usa20520Request, Usa20520Response, Usa20521Request, Usa20521Response, Usa20570Request,
    Usa20570Response, Usa20571Request, Usa20571Response, Usa20590Request, Usa20590Response,
    Usa20930Request, Usa20930Response, Usa20931Request, Usa20931Response, Usa20932Request,
    Usa20932Response, Usa20970Request, Usa20970Response, Usa20971Request, Usa20971Response,
    Usa20972Request, Usa20972Response, Usa23400Request, Usa23400Response, Usa23401Request,
    Usa23401Response, Usa23402Request, Usa23402Response, Usa24100Request, Usa24100Response,
    Usa24101Request, Usa24101Response, Usa24140Request, Usa24140Response, Usa24141Request,
    Usa24141Response, Usa24210Request, Usa24210Response, Usa24211Request, Usa24211Response,
    Usa24220Request, Usa24220Response, Usa24221Request, Usa24221Response, Usa26410Request,
    Usa26410Response, Usa26411Request, Usa26411Response, Usa26412Request, Usa26412Response,
    Usa26413Request, Usa26413Response, Usa26414Request, Usa26414Response,
};

use super::Client;
use crate::runtime::http::{Transport, client::read_pages};

impl<T: Transport> Client<T> {
    /// `ka10099` 조회의 모든 연속 페이지를 원본 응답과 함께 반환
    ///
    /// # Errors
    ///
    /// - 직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석 실패 시 오류 반환
    /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
    pub async fn ka10099(
        &self,
        request: &Ka10099Request,
    ) -> Result<Vec<Page<Ka10099Response>>, ClientError> {
        read_pages(self, request, "ka10099", "/api/dostk/stkinfo").await
    }

    /// `ka10101` 조회의 모든 연속 페이지를 원본 응답과 함께 반환
    ///
    /// # Errors
    ///
    /// - 직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석 실패 시 오류 반환
    /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
    pub async fn ka10101(
        &self,
        request: &Ka10101Request,
    ) -> Result<Vec<Page<Ka10101Response>>, ClientError> {
        read_pages(self, request, "ka10101", "/api/dostk/stkinfo").await
    }

    /// `ka10102` 조회의 모든 연속 페이지를 원본 응답과 함께 반환
    ///
    /// # Errors
    ///
    /// - 직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석 실패 시 오류 반환
    /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
    pub async fn ka10102(
        &self,
        request: &Ka10102Request,
    ) -> Result<Vec<Page<Ka10102Response>>, ClientError> {
        read_pages(self, request, "ka10102", "/api/dostk/stkinfo").await
    }

    /// `usa10099` 조회의 모든 연속 페이지를 원본 응답과 함께 반환
    ///
    /// # Errors
    ///
    /// - 직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석 실패 시 오류 반환
    /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
    pub async fn usa10099(
        &self,
        request: &Usa10099Request,
    ) -> Result<Vec<Page<Usa10099Response>>, ClientError> {
        read_pages(self, request, "usa10099", "/api/us/stkinfo").await
    }

    /// `usa10101` 조회의 모든 연속 페이지를 원본 응답과 함께 반환
    ///
    /// # Errors
    ///
    /// - 직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석 실패 시 오류 반환
    /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
    pub async fn usa10101(
        &self,
        request: &Usa10101Request,
    ) -> Result<Vec<Page<Usa10101Response>>, ClientError> {
        read_pages(self, request, "usa10101", "/api/us/stkinfo").await
    }

    /// `usa10102` 조회의 모든 연속 페이지를 원본 응답과 함께 반환
    ///
    /// # Errors
    ///
    /// - 직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석 실패 시 오류 반환
    /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
    pub async fn usa10102(
        &self,
        request: &Usa10102Request,
    ) -> Result<Vec<Page<Usa10102Response>>, ClientError> {
        read_pages(self, request, "usa10102", "/api/us/stkinfo").await
    }

    /// `usa10104` 조회의 모든 연속 페이지를 원본 응답과 함께 반환
    ///
    /// # Errors
    ///
    /// - 직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석 실패 시 오류 반환
    /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
    pub async fn usa10104(
        &self,
        request: &Usa10104Request,
    ) -> Result<Vec<Page<Usa10104Response>>, ClientError> {
        read_pages(self, request, "usa10104", "/api/us/stkinfo").await
    }

    /// `usa10105` 조회의 모든 연속 페이지를 원본 응답과 함께 반환
    ///
    /// # Errors
    ///
    /// - 직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석 실패 시 오류 반환
    /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
    pub async fn usa10105(
        &self,
        request: &Usa10105Request,
    ) -> Result<Vec<Page<Usa10105Response>>, ClientError> {
        read_pages(self, request, "usa10105", "/api/us/stkinfo").await
    }
}

read!(
    ka00198,
    Ka00198Request,
    Ka00198Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10001,
    Ka10001Request,
    Ka10001Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10002,
    Ka10002Request,
    Ka10002Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10003,
    Ka10003Request,
    Ka10003Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10013,
    Ka10013Request,
    Ka10013Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10015,
    Ka10015Request,
    Ka10015Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10016,
    Ka10016Request,
    Ka10016Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10017,
    Ka10017Request,
    Ka10017Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10018,
    Ka10018Request,
    Ka10018Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10019,
    Ka10019Request,
    Ka10019Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10024,
    Ka10024Request,
    Ka10024Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10025,
    Ka10025Request,
    Ka10025Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10026,
    Ka10026Request,
    Ka10026Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10028,
    Ka10028Request,
    Ka10028Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10043,
    Ka10043Request,
    Ka10043Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10052,
    Ka10052Request,
    Ka10052Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10054,
    Ka10054Request,
    Ka10054Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10055,
    Ka10055Request,
    Ka10055Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10058,
    Ka10058Request,
    Ka10058Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10059,
    Ka10059Request,
    Ka10059Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10061,
    Ka10061Request,
    Ka10061Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10084,
    Ka10084Request,
    Ka10084Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10095,
    Ka10095Request,
    Ka10095Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10100,
    Ka10100Request,
    Ka10100Response,
    "/api/dostk/stkinfo"
);
read!(
    ka10103,
    Ka10103Request,
    Ka10103Response,
    "/api/dostk/stkinfo"
);
read!(
    ka90003,
    Ka90003Request,
    Ka90003Response,
    "/api/dostk/stkinfo"
);
read!(
    ka90004,
    Ka90004Request,
    Ka90004Response,
    "/api/dostk/stkinfo"
);
read!(
    kt20016,
    Kt20016Request,
    Kt20016Response,
    "/api/dostk/stkinfo"
);
read!(
    kt20017,
    Kt20017Request,
    Kt20017Response,
    "/api/dostk/stkinfo"
);

read!(
    ka10004,
    Ka10004Request,
    Ka10004Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10005,
    Ka10005Request,
    Ka10005Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10006,
    Ka10006Request,
    Ka10006Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10007,
    Ka10007Request,
    Ka10007Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10011,
    Ka10011Request,
    Ka10011Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10044,
    Ka10044Request,
    Ka10044Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10045,
    Ka10045Request,
    Ka10045Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10046,
    Ka10046Request,
    Ka10046Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10047,
    Ka10047Request,
    Ka10047Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10063,
    Ka10063Request,
    Ka10063Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10066,
    Ka10066Request,
    Ka10066Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10078,
    Ka10078Request,
    Ka10078Response,
    "/api/dostk/mrkcond"
);
read!(
    ka10086,
    Ka10086Request,
    Ka10086Response,
    "/api/dostk/mrkcond"
);
read!(
    ka50010,
    Ka50010Request,
    Ka50010Response,
    "/api/dostk/mrkcond"
);
read!(
    ka50012,
    Ka50012Request,
    Ka50012Response,
    "/api/dostk/mrkcond"
);
read!(
    ka50087,
    Ka50087Request,
    Ka50087Response,
    "/api/dostk/mrkcond"
);
read!(
    ka50100,
    Ka50100Request,
    Ka50100Response,
    "/api/dostk/mrkcond"
);
read!(
    ka50101,
    Ka50101Request,
    Ka50101Response,
    "/api/dostk/mrkcond"
);
read!(
    ka90005,
    Ka90005Request,
    Ka90005Response,
    "/api/dostk/mrkcond"
);
read!(
    ka90006,
    Ka90006Request,
    Ka90006Response,
    "/api/dostk/mrkcond"
);
read!(
    ka90007,
    Ka90007Request,
    Ka90007Response,
    "/api/dostk/mrkcond"
);
read!(
    ka90008,
    Ka90008Request,
    Ka90008Response,
    "/api/dostk/mrkcond"
);
read!(
    ka90010,
    Ka90010Request,
    Ka90010Response,
    "/api/dostk/mrkcond"
);
read!(
    ka90013,
    Ka90013Request,
    Ka90013Response,
    "/api/dostk/mrkcond"
);

read!(ka07020, Ka07020Request, Ka07020Response, "/api/dostk/news");
read!(ka07021, Ka07021Request, Ka07021Response, "/api/dostk/news");

read!(
    usa10098,
    Usa10098Request,
    Usa10098Response,
    "/api/us/stkinfo"
);
read!(
    usa10100,
    Usa10100Request,
    Usa10100Response,
    "/api/us/stkinfo"
);
read!(
    usa10103,
    Usa10103Request,
    Usa10103Response,
    "/api/us/stkinfo"
);
read!(
    usa20520,
    Usa20520Request,
    Usa20520Response,
    "/api/us/stkinfo"
);
read!(
    usa20521,
    Usa20521Request,
    Usa20521Response,
    "/api/us/stkinfo"
);
read!(
    usa20570,
    Usa20570Request,
    Usa20570Response,
    "/api/us/stkinfo"
);
read!(
    usa20571,
    Usa20571Request,
    Usa20571Response,
    "/api/us/stkinfo"
);
read!(
    usa20930,
    Usa20930Request,
    Usa20930Response,
    "/api/us/stkinfo"
);
read!(
    usa20931,
    Usa20931Request,
    Usa20931Response,
    "/api/us/stkinfo"
);
read!(
    usa20932,
    Usa20932Request,
    Usa20932Response,
    "/api/us/stkinfo"
);
read!(
    usa20970,
    Usa20970Request,
    Usa20970Response,
    "/api/us/stkinfo"
);
read!(
    usa20971,
    Usa20971Request,
    Usa20971Response,
    "/api/us/stkinfo"
);
read!(
    usa20972,
    Usa20972Request,
    Usa20972Response,
    "/api/us/stkinfo"
);
read!(
    usa23400,
    Usa23400Request,
    Usa23400Response,
    "/api/us/stkinfo"
);
read!(
    usa23401,
    Usa23401Request,
    Usa23401Response,
    "/api/us/stkinfo"
);
read!(
    usa23402,
    Usa23402Request,
    Usa23402Response,
    "/api/us/stkinfo"
);
read!(
    usa24100,
    Usa24100Request,
    Usa24100Response,
    "/api/us/stkinfo"
);
read!(
    usa24101,
    Usa24101Request,
    Usa24101Response,
    "/api/us/stkinfo"
);
read!(
    usa24140,
    Usa24140Request,
    Usa24140Response,
    "/api/us/stkinfo"
);
read!(
    usa24141,
    Usa24141Request,
    Usa24141Response,
    "/api/us/stkinfo"
);
read!(
    usa24210,
    Usa24210Request,
    Usa24210Response,
    "/api/us/stkinfo"
);
read!(
    usa24211,
    Usa24211Request,
    Usa24211Response,
    "/api/us/stkinfo"
);
read!(
    usa24220,
    Usa24220Request,
    Usa24220Response,
    "/api/us/stkinfo"
);
read!(
    usa24221,
    Usa24221Request,
    Usa24221Response,
    "/api/us/stkinfo"
);
read!(
    usa26410,
    Usa26410Request,
    Usa26410Response,
    "/api/us/stkinfo"
);
read!(
    usa26411,
    Usa26411Request,
    Usa26411Response,
    "/api/us/stkinfo"
);
read!(
    usa26412,
    Usa26412Request,
    Usa26412Response,
    "/api/us/stkinfo"
);
read!(
    usa26413,
    Usa26413Request,
    Usa26413Response,
    "/api/us/stkinfo"
);
read!(
    usa26414,
    Usa26414Request,
    Usa26414Response,
    "/api/us/stkinfo"
);

read!(
    usa20100,
    Usa20100Request,
    Usa20100Response,
    "/api/us/mrkcond"
);
read!(
    usa20101,
    Usa20101Request,
    Usa20101Response,
    "/api/us/mrkcond"
);
read!(
    usa20150,
    Usa20150Request,
    Usa20150Response,
    "/api/us/mrkcond"
);
read!(
    usa20151,
    Usa20151Request,
    Usa20151Response,
    "/api/us/mrkcond"
);
read!(
    usa20590,
    Usa20590Request,
    Usa20590Response,
    "/api/us/mrkcond"
);
