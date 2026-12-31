//! WS 인터페이스에서 제공하는 조건검색 API별 호출
use kiwoom_core::ClientError;
use kiwoom_domain::ws::conditions::{
    Ka10171Request, Ka10171Response, Ka10172Request, Ka10172Response, Ka10173Request,
    Ka10173Response, Ka10174Request, Ka10174Response, Usa20280Request, Usa20280Response,
    Usa20281Request, Usa20281Response, Usa20290Request, Usa20290Response, Usa20291Request,
    Usa20291Response,
};

use super::{WsReply, WsSession, WsTransport};

// API별 호출도 봉인된 WsRequest 계약에 따라 세션에서 검증하고 응답 대기
impl<T: WsTransport> WsSession<T> {
    /// `ka10171` 조건검색 요청 검증 후 typed 응답과 원본·성공 확인 여부 반환
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 요청 검증·송수신·응답 해석에 실패하면 오류 반환
    /// - 시간·프레임·대기열 한도 초과나 브로커 거절 등은 [`Self::call`] 참고
    pub async fn ka10171(
        &mut self,
        request: &Ka10171Request,
    ) -> Result<WsReply<Ka10171Response>, ClientError> {
        self.call(request).await
    }

    /// `ka10172` 조건검색 요청 검증 후 typed 응답과 원본·성공 확인 여부 반환
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 요청 검증·송수신·응답 해석에 실패하면 오류 반환
    /// - 시간·프레임·대기열 한도 초과나 브로커 거절 등은 [`Self::call`] 참고
    pub async fn ka10172(
        &mut self,
        request: &Ka10172Request,
    ) -> Result<WsReply<Ka10172Response>, ClientError> {
        self.call(request).await
    }

    /// `ka10173` 조건검색 요청 검증 후 typed 응답과 원본·성공 확인 여부 반환
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 요청 검증·송수신·응답 해석에 실패하면 오류 반환
    /// - 시간·프레임·대기열 한도 초과나 브로커 거절 등은 [`Self::call`] 참고
    pub async fn ka10173(
        &mut self,
        request: &Ka10173Request,
    ) -> Result<WsReply<Ka10173Response>, ClientError> {
        self.call(request).await
    }

    /// `ka10174` 조건검색 요청 검증 후 typed 응답과 원본·성공 확인 여부 반환
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 요청 검증·송수신·응답 해석에 실패하면 오류 반환
    /// - 시간·프레임·대기열 한도 초과나 브로커 거절 등은 [`Self::call`] 참고
    pub async fn ka10174(
        &mut self,
        request: &Ka10174Request,
    ) -> Result<WsReply<Ka10174Response>, ClientError> {
        self.call(request).await
    }

    /// `usa20280` 조건검색 요청 검증 후 typed 응답과 원본·성공 확인 여부 반환
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 요청 검증·송수신·응답 해석에 실패하면 오류 반환
    /// - 시간·프레임·대기열 한도 초과나 브로커 거절 등은 [`Self::call`] 참고
    pub async fn usa20280(
        &mut self,
        request: &Usa20280Request,
    ) -> Result<WsReply<Usa20280Response>, ClientError> {
        self.call(request).await
    }

    /// `usa20281` 조건검색 요청 검증 후 typed 응답과 원본·성공 확인 여부 반환
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 요청 검증·송수신·응답 해석에 실패하면 오류 반환
    /// - 시간·프레임·대기열 한도 초과나 브로커 거절 등은 [`Self::call`] 참고
    pub async fn usa20281(
        &mut self,
        request: &Usa20281Request,
    ) -> Result<WsReply<Usa20281Response>, ClientError> {
        self.call(request).await
    }

    /// `usa20290` 조건검색 요청 검증 후 typed 응답과 원본·성공 확인 여부 반환
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 요청 검증·송수신·응답 해석에 실패하면 오류 반환
    /// - 시간·프레임·대기열 한도 초과나 브로커 거절 등은 [`Self::call`] 참고
    pub async fn usa20290(
        &mut self,
        request: &Usa20290Request,
    ) -> Result<WsReply<Usa20290Response>, ClientError> {
        self.call(request).await
    }

    /// `usa20291` 조건검색 요청 검증 후 typed 응답과 원본·성공 확인 여부 반환
    ///
    /// # Errors
    ///
    /// - 인증된 세션이 없거나 요청 검증·송수신·응답 해석에 실패하면 오류 반환
    /// - 시간·프레임·대기열 한도 초과나 브로커 거절 등은 [`Self::call`] 참고
    pub async fn usa20291(
        &mut self,
        request: &Usa20291Request,
    ) -> Result<WsReply<Usa20291Response>, ClientError> {
        self.call(request).await
    }
}
