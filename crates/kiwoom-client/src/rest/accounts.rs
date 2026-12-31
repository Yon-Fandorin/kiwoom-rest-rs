//! domain의 계약과 검증을 사용하는 accounts 영역의 REST 호출

use kiwoom_core::{ClientError, Page};
use kiwoom_domain::accounts::{
    Ka00001Request, Ka00001Response, Ka01690Request, Ka01690Response, Ka10072Request,
    Ka10072Response, Ka10073Request, Ka10073Response, Ka10074Request, Ka10074Response,
    Ka10075Request, Ka10075Response, Ka10076Request, Ka10076Response, Ka10077Request,
    Ka10077Response, Ka10085Request, Ka10085Response, Ka10088Request, Ka10088Response,
    Ka10170Request, Ka10170Response, Kt00001Request, Kt00001Response, Kt00002Request,
    Kt00002Response, Kt00003Request, Kt00003Response, Kt00004Request, Kt00004Response,
    Kt00005Request, Kt00005Response, Kt00007Request, Kt00007Response, Kt00008Request,
    Kt00008Response, Kt00009Request, Kt00009Response, Kt00010Request, Kt00010Response,
    Kt00011Request, Kt00011Response, Kt00012Request, Kt00012Response, Kt00013Request,
    Kt00013Response, Kt00015Request, Kt00015Response, Kt00016Request, Kt00016Response,
    Kt00017Request, Kt00017Response, Kt00018Request, Kt00018Response, Kt50020Request,
    Kt50020Response, Kt50021Request, Kt50021Response, Kt50030Request, Kt50030Response,
    Kt50031Request, Kt50031Response, Kt50032Request, Kt50032Response, Kt50075Request,
    Kt50075Response, Usa21670Request, Usa21670Response, Usa21680Request, Usa21680Response,
    Usa21690Request, Usa21690Response, Usa21730Request, Usa21730Response, Usa21731Request,
    Usa21731Response, Usa21732Request, Usa21732Response, Ust21050Request, Ust21050Response,
    Ust21070Request, Ust21070Response, Ust21100Request, Ust21100Response, Ust21110Request,
    Ust21110Response, Ust21111Request, Ust21111Response, Ust21120Request, Ust21120Response,
    Ust21121Request, Ust21121Response, Ust21131Request, Ust21131Response, Ust21132Request,
    Ust21132Response, Ust21150Request, Ust21150Response, Ust21160Request, Ust21160Response,
    Ust21170Request, Ust21170Response, Ust21180Request, Ust21180Response, Ust21510Request,
    Ust21510Response, Ust21530Request, Ust21530Response, Ust21610Request, Ust21610Response,
    Ust21620Request, Ust21620Response, Ust21630Request, Ust21630Response, Ust21640Request,
    Ust21640Response, Ust21650Request, Ust21650Response, Ust21660Request, Ust21660Response,
    Ust21661Request, Ust21661Response,
};

use super::Client;
use crate::runtime::http::{
    Transport,
    client::{read_page, read_pages},
};

impl<T: Transport> Client<T> {
    /// 국내주식 거래 이력 한 페이지와 원본 연속 조회 헤더 반환
    ///
    /// 전체 조회의 완료 여부는 호출자가 수집한 페이지의 연속성을 검증해 판단
    ///
    /// # Errors
    ///
    /// - 요청 검증에 실패하거나 커서가 비었거나 공백뿐이거나 50바이트를 넘거나 제어 문자·비ASCII
    ///   문자를 포함하면 거부
    /// - 직렬화·전송 실패, 브로커 거절 또는 응답 헤더·본문 해석 오류 시 오류 반환
    pub async fn kt00015_page(
        &self,
        request: &Kt00015Request,
        continuation: Option<&str>,
    ) -> Result<Page<Kt00015Response>, ClientError> {
        request.validate()?;
        read_page(self, request, "kt00015", "/api/dostk/acnt", continuation).await
    }

    /// 문서화된 typed 필터로 미국주식 거래 이력 한 페이지 조회
    ///
    /// 전체 조회의 완료 여부는 호출자가 수집한 페이지의 연속성을 검증해 판단
    ///
    /// # Errors
    ///
    /// - 요청 검증에 실패하거나 커서가 비었거나 공백뿐이거나 50바이트를 넘거나 제어 문자·비ASCII
    ///   문자를 포함하면 거부
    /// - 직렬화·전송 실패, 브로커 거절 또는 응답 헤더·본문 해석 오류 시 오류 반환
    pub async fn ust21100_page(
        &self,
        request: &Ust21100Request,
        continuation: Option<&str>,
    ) -> Result<Page<Ust21100Response>, ClientError> {
        request.validate()?;
        read_page(self, request, "ust21100", "/api/us/acnt", continuation).await
    }
}

read!(kt00015, Kt00015Request, Kt00015Response, "/api/dostk/acnt");
read!(ust21100, Ust21100Request, Ust21100Response, "/api/us/acnt");

read!(ka00001, Ka00001Request, Ka00001Response, "/api/dostk/acnt");
read!(ka01690, Ka01690Request, Ka01690Response, "/api/dostk/acnt");
read!(ka10072, Ka10072Request, Ka10072Response, "/api/dostk/acnt");
read!(ka10073, Ka10073Request, Ka10073Response, "/api/dostk/acnt");
read!(ka10074, Ka10074Request, Ka10074Response, "/api/dostk/acnt");
read!(ka10075, Ka10075Request, Ka10075Response, "/api/dostk/acnt");
read!(ka10076, Ka10076Request, Ka10076Response, "/api/dostk/acnt");
read!(ka10077, Ka10077Request, Ka10077Response, "/api/dostk/acnt");
read!(ka10085, Ka10085Request, Ka10085Response, "/api/dostk/acnt");
read!(ka10088, Ka10088Request, Ka10088Response, "/api/dostk/acnt");
read!(ka10170, Ka10170Request, Ka10170Response, "/api/dostk/acnt");
read!(kt00001, Kt00001Request, Kt00001Response, "/api/dostk/acnt");
read!(kt00002, Kt00002Request, Kt00002Response, "/api/dostk/acnt");
read!(kt00003, Kt00003Request, Kt00003Response, "/api/dostk/acnt");
read!(kt00004, Kt00004Request, Kt00004Response, "/api/dostk/acnt");
read!(kt00005, Kt00005Request, Kt00005Response, "/api/dostk/acnt");
read!(kt00007, Kt00007Request, Kt00007Response, "/api/dostk/acnt");
read!(kt00008, Kt00008Request, Kt00008Response, "/api/dostk/acnt");
read!(kt00009, Kt00009Request, Kt00009Response, "/api/dostk/acnt");
read!(kt00010, Kt00010Request, Kt00010Response, "/api/dostk/acnt");
read!(kt00011, Kt00011Request, Kt00011Response, "/api/dostk/acnt");
read!(kt00012, Kt00012Request, Kt00012Response, "/api/dostk/acnt");
read!(kt00013, Kt00013Request, Kt00013Response, "/api/dostk/acnt");
read!(kt00016, Kt00016Request, Kt00016Response, "/api/dostk/acnt");
read!(kt00017, Kt00017Request, Kt00017Response, "/api/dostk/acnt");
read!(kt00018, Kt00018Request, Kt00018Response, "/api/dostk/acnt");
read!(kt50020, Kt50020Request, Kt50020Response, "/api/dostk/acnt");
read!(kt50021, Kt50021Request, Kt50021Response, "/api/dostk/acnt");
read!(kt50030, Kt50030Request, Kt50030Response, "/api/dostk/acnt");
read!(kt50031, Kt50031Request, Kt50031Response, "/api/dostk/acnt");
read!(kt50032, Kt50032Request, Kt50032Response, "/api/dostk/acnt");
read!(kt50075, Kt50075Request, Kt50075Response, "/api/dostk/acnt");

read!(usa21670, Usa21670Request, Usa21670Response, "/api/us/acnt");
read!(usa21680, Usa21680Request, Usa21680Response, "/api/us/acnt");
read!(usa21690, Usa21690Request, Usa21690Response, "/api/us/acnt");
read!(usa21730, Usa21730Request, Usa21730Response, "/api/us/acnt");
read!(usa21731, Usa21731Request, Usa21731Response, "/api/us/acnt");
read!(usa21732, Usa21732Request, Usa21732Response, "/api/us/acnt");
read!(ust21050, Ust21050Request, Ust21050Response, "/api/us/acnt");
read!(ust21070, Ust21070Request, Ust21070Response, "/api/us/acnt");
read!(ust21110, Ust21110Request, Ust21110Response, "/api/us/acnt");
read!(ust21111, Ust21111Request, Ust21111Response, "/api/us/acnt");
read!(ust21120, Ust21120Request, Ust21120Response, "/api/us/acnt");
read!(ust21121, Ust21121Request, Ust21121Response, "/api/us/acnt");
read!(ust21131, Ust21131Request, Ust21131Response, "/api/us/acnt");
read!(ust21132, Ust21132Request, Ust21132Response, "/api/us/acnt");
read!(ust21150, Ust21150Request, Ust21150Response, "/api/us/acnt");
read!(ust21160, Ust21160Request, Ust21160Response, "/api/us/acnt");
read!(ust21170, Ust21170Request, Ust21170Response, "/api/us/acnt");
read!(ust21180, Ust21180Request, Ust21180Response, "/api/us/acnt");
read!(ust21510, Ust21510Request, Ust21510Response, "/api/us/acnt");
read!(ust21530, Ust21530Request, Ust21530Response, "/api/us/acnt");
read!(ust21610, Ust21610Request, Ust21610Response, "/api/us/acnt");
read!(ust21620, Ust21620Request, Ust21620Response, "/api/us/acnt");
read!(ust21630, Ust21630Request, Ust21630Response, "/api/us/acnt");
read!(ust21640, Ust21640Request, Ust21640Response, "/api/us/acnt");
read!(ust21650, Ust21650Request, Ust21650Response, "/api/us/acnt");
read!(ust21660, Ust21660Request, Ust21660Response, "/api/us/acnt");
read!(ust21661, Ust21661Request, Ust21661Response, "/api/us/acnt");
