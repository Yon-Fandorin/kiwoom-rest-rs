//! ACK를 확인한 구독 변경만 복구 설정에 반영하는 작업

use kiwoom_domain::ws::{
    conditions::{
        Ka10173Request, Ka10173Response, Ka10174Request, Ka10174Response, Usa20290Request,
        Usa20290Response, Usa20291Request, Usa20291Response,
    },
    subscription::{RealtimeSubscription, RegistrationAcknowledgement},
};

use super::{
    super::session::{WsReply, WsRequest},
    GapReason, WsRecovery, WsTransportFactory,
    configuration::{ConditionMarket, ConditionSubscription, ConfirmedConfiguration},
};
use crate::ClientError;

impl<F: WsTransportFactory> WsRecovery<F> {
    /// ACK로 확인한 변경만 복구 설정에 반영
    ///
    /// 결과가 불확실한 변경은 재실행하지 않음
    /// 새 입출력 전에 호출자가 명시적으로 복구해야 함
    ///
    /// # Errors
    ///
    /// - 교체 모드로 제거하거나 미등록 항목을 제거하거나 그룹·항목 한도를 넘으면 거부
    /// - 변경 요청이나 재등록 요청이 프레임 크기 한도를 넘으면 기존 세션을 유지한 채 거부
    /// - 종료 후 또는 세션이 없을 때는 구독 변경 거부
    /// - 공백 기록이 가득 찼거나 직렬화·호출에 실패하면 오류 반환
    /// - 성공 응답이 없거나 응답에 포함된 그룹 번호가 요청과 다르면 거부
    pub async fn subscribe(
        &mut self,
        request: &RealtimeSubscription,
    ) -> Result<WsReply<RegistrationAcknowledgement>, ClientError> {
        let proposed = self.configuration.proposed_feed_change(
            request,
            self.options.max_groups,
            self.options.max_entries,
            self.session_options.max_frame_bytes,
        )?;
        if self.session.is_none() {
            return Err(ClientError::Protocol("WebSocket recovery required"));
        }
        self.begin(GapReason::SubscriptionUncertain)?;
        let mut session = self.session.take().ok_or(ClientError::Transport)?;
        let result = session.call(request).await.and_then(|reply| {
            ConfirmedConfiguration::confirmed_ack(&reply)?;
            Ok(reply)
        });
        match result {
            Ok(reply) => {
                self.configuration.commit_feed_change(proposed);
                self.finish_success(session);
                Ok(reply)
            },
            Err(error) => {
                self.finish_failure();
                Err(error)
            },
        }
    }

    /// 국내 연속 조건검색의 등록 ACK를 확인한 뒤 설정에 반영
    ///
    /// 순번이 다른 응답은 대기열에 보관하고 요청과 일치하는 응답을 계속 기다림
    ///
    /// # Errors
    ///
    /// - 요청이 유효하지 않거나 프레임 크기 또는 전체 항목 한도를 넘으면 거부
    /// - 기존 조건을 해제하지 않고 같은 순번의 거래소를 바꾸려는 경우에도 거부
    /// - 종료 후 또는 세션이 없을 때는 조건 변경 거부
    /// - 공백 기록이 가득 찼거나 호출에 실패하면 오류 반환
    /// - 기한이나 프레임·대기열 한도를 넘거나 성공을 확인할 수 없으면 오류 반환
    pub async fn subscribe_domestic_condition(
        &mut self,
        request: &Ka10173Request,
    ) -> Result<WsReply<Ka10173Response>, ClientError> {
        let key = (ConditionMarket::Domestic, request.seq.clone());
        self.configuration.check_domestic_exchange(request, &key)?;
        self.condition_change(
            request,
            key,
            Some(ConditionSubscription::Domestic(request.clone())),
        )
        .await
    }

    /// 미국 연속 조건검색의 등록 ACK를 확인한 뒤 설정에 반영
    ///
    /// 순번이 다른 응답은 대기열에 보관하고 요청과 일치하는 응답을 계속 기다림
    ///
    /// # Errors
    ///
    /// - 요청이 유효하지 않거나 프레임 크기 또는 전체 항목 한도를 넘으면 거부
    /// - 종료 후 또는 세션이 없을 때는 조건 변경 거부
    /// - 공백 기록이 가득 찼거나 호출에 실패하면 오류 반환
    /// - 기한이나 프레임·대기열 한도를 넘거나 성공을 확인할 수 없으면 오류 반환
    pub async fn subscribe_us_condition(
        &mut self,
        request: &Usa20290Request,
    ) -> Result<WsReply<Usa20290Response>, ClientError> {
        self.condition_change(
            request,
            (ConditionMarket::Us, request.seq.clone()),
            Some(ConditionSubscription::Us(request.clone())),
        )
        .await
    }

    /// 확인된 국내 연속 조건검색을 해제하고 성공 ACK를 받은 뒤 설정에서 제거
    ///
    /// 순번이 다른 응답은 대기열에 보관하고 요청과 일치하는 응답을 계속 기다림
    ///
    /// # Errors
    ///
    /// - 요청이 유효하지 않거나 프레임 크기 한도를 넘거나 해당 시장과 순번으로 등록한 조건이 없으면
    ///   거부
    /// - 종료 후 또는 세션이 없을 때는 조건 변경 거부
    /// - 공백 기록이 가득 찼거나 호출에 실패하면 오류 반환
    /// - 기한이나 프레임·대기열 한도를 넘거나 성공을 확인할 수 없으면 오류 반환
    pub async fn clear_domestic_condition(
        &mut self,
        request: &Ka10174Request,
    ) -> Result<WsReply<Ka10174Response>, ClientError> {
        self.condition_change(
            request,
            (ConditionMarket::Domestic, request.seq.clone()),
            None,
        )
        .await
    }

    /// 확인된 미국 연속 조건검색을 해제하고 성공 ACK를 받은 뒤 설정에서 제거
    ///
    /// 순번이 다른 응답은 대기열에 보관하고 요청과 일치하는 응답을 계속 기다림
    ///
    /// # Errors
    ///
    /// - 요청이 유효하지 않거나 프레임 크기 한도를 넘거나 해당 시장과 순번으로 등록한 조건이 없으면
    ///   거부
    /// - 종료 후 또는 세션이 없을 때는 조건 변경 거부
    /// - 공백 기록이 가득 찼거나 호출에 실패하면 오류 반환
    /// - 기한이나 프레임·대기열 한도를 넘거나 성공을 확인할 수 없으면 오류 반환
    pub async fn clear_us_condition(
        &mut self,
        request: &Usa20291Request,
    ) -> Result<WsReply<Usa20291Response>, ClientError> {
        self.condition_change(request, (ConditionMarket::Us, request.seq.clone()), None)
            .await
    }

    async fn condition_change<Q: WsRequest>(
        &mut self,
        request: &Q,
        key: (ConditionMarket, String),
        change: Option<ConditionSubscription>,
    ) -> Result<WsReply<Q::Response>, ClientError> {
        self.configuration.check_condition_change(
            request,
            &key,
            change.is_some(),
            self.options.max_entries,
            self.session_options.max_frame_bytes,
        )?;
        if self.session.is_none() {
            return Err(ClientError::Protocol("WebSocket recovery required"));
        }
        self.begin(GapReason::SubscriptionUncertain)?;
        self.condition_snapshots.clear();
        let mut session = self.session.take().ok_or(ClientError::Transport)?;
        let result = session.call(request).await.and_then(|reply| {
            ConfirmedConfiguration::condition_ack(&reply, &key.1)?;
            Ok(reply)
        });
        match result {
            Ok(reply) => {
                self.configuration.commit_condition_change(key, change);
                self.finish_success(session);
                Ok(reply)
            },
            Err(error) => {
                self.finish_failure();
                Err(error)
            },
        }
    }
}
