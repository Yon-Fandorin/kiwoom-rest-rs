//! domain의 계약과 검증을 사용하는 charts 영역의 REST 호출

use kiwoom_core::{ClientError, Page};
use kiwoom_domain::charts::{
    Ka10010Request, Ka10010Response, Ka10051Request, Ka10051Response, Ka10060Request,
    Ka10060Response, Ka10064Request, Ka10064Response, Ka10079Request, Ka10079Response,
    Ka10080Request, Ka10080Response, Ka10081Request, Ka10081Response, Ka10082Request,
    Ka10082Response, Ka10083Request, Ka10083Response, Ka10094Request, Ka10094Response,
    Ka11079Request, Ka11079Response, Ka11080Request, Ka11080Response, Ka11081Request,
    Ka11081Response, Ka11082Request, Ka11082Response, Ka11083Request, Ka11083Response,
    Ka11094Request, Ka11094Response, Ka20001Request, Ka20001Response, Ka20002Request,
    Ka20002Response, Ka20003Request, Ka20003Response, Ka20004Request, Ka20004Response,
    Ka20005Request, Ka20005Response, Ka20006Request, Ka20006Response, Ka20007Request,
    Ka20007Response, Ka20008Request, Ka20008Response, Ka20009Request, Ka20009Response,
    Ka20019Request, Ka20019Response, Ka50079Request, Ka50079Response, Ka50080Request,
    Ka50080Response, Ka50081Request, Ka50081Response, Ka50082Request, Ka50082Response,
    Ka50083Request, Ka50083Response, Ka50091Request, Ka50091Response, Ka50092Request,
    Ka50092Response, Usa06010Request, Usa06010Response, Usa06011Request, Usa06011Response,
    Usa06012Request, Usa06012Response, Usa06013Request, Usa06013Response, Usa06014Request,
    Usa06014Response, Usa06015Request, Usa06015Response, Usa06016Request, Usa06016Response,
    Usa23000Request, Usa23000Response, Usa23100Request, Usa23100Response,
};

use super::Client;
use crate::runtime::http::{Transport, client::read_pages};

read!(ka10010, Ka10010Request, Ka10010Response, "/api/dostk/sect");
read!(ka10051, Ka10051Request, Ka10051Response, "/api/dostk/sect");
read!(ka20001, Ka20001Request, Ka20001Response, "/api/dostk/sect");
read!(ka20002, Ka20002Request, Ka20002Response, "/api/dostk/sect");
read!(ka20003, Ka20003Request, Ka20003Response, "/api/dostk/sect");
read!(ka20009, Ka20009Request, Ka20009Response, "/api/dostk/sect");

read!(ka10060, Ka10060Request, Ka10060Response, "/api/dostk/chart");
read!(ka10064, Ka10064Request, Ka10064Response, "/api/dostk/chart");
read!(ka10079, Ka10079Request, Ka10079Response, "/api/dostk/chart");
read!(ka11079, Ka11079Request, Ka11079Response, "/api/dostk/chart");
read!(ka10080, Ka10080Request, Ka10080Response, "/api/dostk/chart");
read!(ka11080, Ka11080Request, Ka11080Response, "/api/dostk/chart");
read!(ka10081, Ka10081Request, Ka10081Response, "/api/dostk/chart");
read!(ka10082, Ka10082Request, Ka10082Response, "/api/dostk/chart");
read!(ka10083, Ka10083Request, Ka10083Response, "/api/dostk/chart");
read!(ka11081, Ka11081Request, Ka11081Response, "/api/dostk/chart");
read!(ka11082, Ka11082Request, Ka11082Response, "/api/dostk/chart");
read!(ka11083, Ka11083Request, Ka11083Response, "/api/dostk/chart");
read!(ka10094, Ka10094Request, Ka10094Response, "/api/dostk/chart");
read!(ka11094, Ka11094Request, Ka11094Response, "/api/dostk/chart");
read!(ka20004, Ka20004Request, Ka20004Response, "/api/dostk/chart");
read!(ka20005, Ka20005Request, Ka20005Response, "/api/dostk/chart");
read!(ka20006, Ka20006Request, Ka20006Response, "/api/dostk/chart");
read!(ka20007, Ka20007Request, Ka20007Response, "/api/dostk/chart");
read!(ka20008, Ka20008Request, Ka20008Response, "/api/dostk/chart");
read!(ka20019, Ka20019Request, Ka20019Response, "/api/dostk/chart");
read!(ka50079, Ka50079Request, Ka50079Response, "/api/dostk/chart");
read!(ka50080, Ka50080Request, Ka50080Response, "/api/dostk/chart");
read!(ka50081, Ka50081Request, Ka50081Response, "/api/dostk/chart");
read!(ka50082, Ka50082Request, Ka50082Response, "/api/dostk/chart");
read!(ka50083, Ka50083Request, Ka50083Response, "/api/dostk/chart");
read!(ka50091, Ka50091Request, Ka50091Response, "/api/dostk/chart");
read!(ka50092, Ka50092Request, Ka50092Response, "/api/dostk/chart");

read!(usa23000, Usa23000Request, Usa23000Response, "/api/us/sect");
read!(usa23100, Usa23100Request, Usa23100Response, "/api/us/sect");

read!(usa06010, Usa06010Request, Usa06010Response, "/api/us/chart");
read!(usa06011, Usa06011Request, Usa06011Response, "/api/us/chart");
read!(usa06012, Usa06012Request, Usa06012Response, "/api/us/chart");
read!(usa06013, Usa06013Request, Usa06013Response, "/api/us/chart");
read!(usa06014, Usa06014Request, Usa06014Response, "/api/us/chart");
read!(usa06015, Usa06015Request, Usa06015Response, "/api/us/chart");
read!(usa06016, Usa06016Request, Usa06016Response, "/api/us/chart");
