//! REST 최상위 호출 인터페이스
//!
//! 계약은 domain에서 정의
//! 호출 정책과 통신은 내부 실행 계층에서 담당
pub use crate::runtime::http::{
    Client, ClientOptions, Environment, HttpAuth, HttpOptions, HttpRequest, HttpResponse,
    HttpTransport, Page, Transport, WritePolicy,
};

macro_rules! read {
    ($method:ident, $req:ident, $res:ident, $path:literal) => {
        impl<T: Transport> Client<T> {
            /// 계약 검증 후 연속 조회 페이지와 원본 응답을 함께 반환
            ///
            /// # Errors
            ///
            /// - 요청 검증·직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석
            ///   실패 시 오류 반환
            /// - 연속 조회 정보가 잘못되거나 페이지 상한을 넘으면 오류 반환
            pub async fn $method(&self, request: &$req) -> Result<Vec<Page<$res>>, ClientError> {
                request.validate()?;
                read_pages(self, request, stringify!($method), $path).await
            }
        }
    };
}

macro_rules! mutation {
    ($method:ident, $req:ident, $res:ident, $path:literal) => {
        impl<T: Transport> Client<T> {
            /// 명시적 실행 허용을 먼저 확인한 뒤 금융 요청을 한 번만 전송
            ///
            /// # Errors
            ///
            /// - 금융 변경을 명시적으로 허용하지 않으면 검증 전에 [`ClientError::WritesDisabled`]
            ///   반환
            /// - 요청 검증·직렬화나 전송 실패, HTTP 오류, 0이 아닌 `return_code` 또는 응답 해석
            ///   실패 시 오류 반환
            pub async fn $method(&self, request: &$req) -> Result<Page<$res>, ClientError> {
                self.require_write_opt_in()?;
                request.validate()?;
                write_once(self, request, stringify!($method), $path).await
            }
        }
    };
}

mod accounts;
mod analytics;
mod charts;
mod market;
mod oauth;
mod orders;
mod products;
