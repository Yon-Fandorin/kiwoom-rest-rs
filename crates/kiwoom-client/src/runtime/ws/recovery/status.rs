//! 호출자에게 보여주는 연결·공백·초기 결과

use serde_json::Value;

/// 데이터 연속성을 확인하지 못한 작업의 구분
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum GapReason {
    /// 새 연결·구독 재등록 작업
    Recovery,

    /// 구독 변경 결과가 미확정인 작업
    SubscriptionUncertain,

    /// 수신 결과가 미확정인 작업
    ReceiveUncertain,
}

/// 해당 연결 세대에 남은 미해결 공백
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RecoveryGap {
    /// 공백이 기록된 연결 세대
    pub generation: u64,

    /// 미확정 작업의 사유
    pub reason: GapReason,
}

/// 현재 로컬 연결·확인된 설정·공백 상태의 조회 결과
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct RecoveryStatus {
    /// 인증된 세션 보유 여부
    ///
    /// 서버 생존 여부는 확인하지 않음
    pub connected: bool,

    /// 종료 후 새 작업을 허용하지 않는 상태
    pub shutdown: bool,

    /// 마지막 ACK로 확인한 실시간 그룹 개수
    pub confirmed_groups: usize,

    /// 마지막 ACK로 확인한 실시간 원자 항목 개수
    pub confirmed_entries: usize,

    /// 시장·순번으로 구분한 연속 조건검색 개수
    pub confirmed_conditions: usize,

    /// 현재 연결과 확인된 설정이 일치하는 세대
    pub confirmed_generation: Option<u64>,

    /// 완료된 실패와 진행 중 미확정 작업의 공백 목록
    pub unresolved_gaps: Vec<RecoveryGap>,

    /// 항상 `false`
    ///
    /// 이 API에서는 기준 이력과의 대사를 제공하지 않음
    pub history_verified_complete: bool,
}

/// 완전히 성공한 구독 복구에서 받은 조건검색 초기 결과
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct ConditionReplaySnapshot {
    /// 결과를 얻은 연결 세대
    pub generation: u64,

    /// 재등록한 조건검색 계약 식별자
    pub api_id: &'static str,

    /// 재등록 요청의 조건 순번으로, 응답에서 `seq`가 생략돼도 보존
    pub requested_seq: String,

    /// 알 수 없는 필드까지 보존한 초기 응답 JSON
    pub raw: Value,
}
