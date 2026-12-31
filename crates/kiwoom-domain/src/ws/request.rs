//! 전송·세션 상태를 참조하지 않는 봉인된 요청 메타데이터 계약

use serde::{Serialize, de::DeserializeOwned};

use super::sealed::Sealed;
use crate::ClientError;

/// 세션에서 호출할 수 있는 봉인된 typed 요청 계약
pub trait WsRequest: Sealed + Serialize {
    /// 해당 요청의 typed 응답
    type Response: DeserializeOwned;

    /// 등록된 공개 계약의 식별자
    /// 실시간 구독 요청은 첫 번째 `data` 항목의 피드 ID를 반환
    fn api_id(&self) -> &'static str;

    /// 응답으로 받을 수 있는 서비스 이름
    fn expected_services(&self) -> &'static [&'static str];

    /// 전송 전에 확인할 요청 제약
    ///
    /// # Errors
    ///
    /// 구독 그룹·항목 또는 조건검색 서비스와 입력값이 요청별 제약을 위반하면 거부
    fn validate(&self) -> Result<(), ClientError>;
}
