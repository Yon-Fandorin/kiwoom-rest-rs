//! 실시간 구독 그룹의 등록·해제 요청과 확인 응답

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::{RealtimeType, RegistrationElements, SubscriptionEntry};
use crate::{
    ClientError,
    ws::{
        limits::{DOMESTIC_GROUP_MAX_BYTES, GROUP_TOO_LONG},
        request::WsRequest,
        sealed::Sealed,
    },
};

/// 그룹의 항목을 등록하거나 해제할 서비스 선택
#[derive(Debug, Clone, Copy, Serialize)]
pub enum SubscriptionAction {
    /// `REG` 등록 요청
    #[serde(rename = "REG")]
    Register,

    /// `REMOVE` 해제 요청
    #[serde(rename = "REMOVE")]
    Remove,
}

/// 그룹의 기존 항목을 교체할지 유지할지 선택
#[derive(Debug, Clone, Copy, Serialize)]
pub enum RefreshMode {
    /// `refresh="0"`으로 기존 그룹 항목 교체
    #[serde(rename = "0")]
    ReplaceGroup,

    /// `refresh="1"`으로 기존 그룹 항목 유지
    #[serde(rename = "1")]
    KeepGroup,
}

/// 그룹·항목 형식을 검증한 REG/REMOVE 요청
/// 생성 시 전송하지 않음
///
/// * [`00`](https://openapi.kiwoom.com/guide/apiGuideContents/14/00) 국내 주문·체결
/// * [`04`](https://openapi.kiwoom.com/guide/apiGuideContents/14/04) 국내 잔고
/// * [`0A`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0A) 주식 기세
/// * [`0B`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0B) 주식 체결
/// * [`0C`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0C) 주식 우선호가
/// * [`0D`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0D) 주식 호가 잔량
/// * [`0E`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0E) 주식 시간외 호가
/// * [`0F`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0F) 당일 주식 거래원
/// * [`0G`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0G) ETF 순자산가치
/// * [`0H`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0H) 주식 예상 체결
/// * [`0I`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0I) 국제 금 환산 가격
/// * [`0J`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0J) 업종 지수
/// * [`0U`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0U) 업종 등락
/// * [`0g`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0g) 주식 종목 정보
/// * [`0m`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0m) ELW 이론가
/// * [`0s`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0s) 장 시작 시간
/// * [`0u`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0u) ELW 지표
/// * [`0w`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0w) 종목별 프로그램 매매
/// * [`1h`](https://openapi.kiwoom.com/guide/apiGuideContents/14/1h) 변동성 완화장치 발동·해제
/// * [`F4`](https://openapi.kiwoom.com/guide/apiGuideContents/40/F4) 미국 주식 주문 확인
/// * [`F5`](https://openapi.kiwoom.com/guide/apiGuideContents/40/F5) 미국 주식 체결
/// * [`FE`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FE) 미국 주식 체결가
/// * [`FT`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FT) 미국 주식 10단계 호가
#[derive(Debug, Clone, Serialize)]
pub struct RealtimeSubscription {
    trnm: SubscriptionAction,
    grp_no: String,
    refresh: RefreshMode,
    data: Vec<SubscriptionEntry>,
}

impl RealtimeSubscription {
    /// 그룹 번호를 ASCII 숫자로 제한하는 것은 SDK의 자체 규칙
    /// 국내 피드가 포함되면 그룹 번호 길이를 최대 네 바이트로 제한
    /// `WsRecovery`에서 해제할 때는 [`RefreshMode::KeepGroup`]으로 이미 등록이 확인된 항목만 지정
    ///
    /// # Errors
    ///
    /// - 그룹이 비었거나 숫자 이외의 문자가 있거나 국내 그룹 길이를 초과하면 거부
    /// - 등록·해제할 항목이 없어도 거부
    pub fn new(
        action: SubscriptionAction,
        group: &str,
        refresh: RefreshMode,
        data: Vec<SubscriptionEntry>,
    ) -> Result<Self, ClientError> {
        validate_group(group, &data)?;

        Ok(Self {
            trnm: action,
            grp_no: group.into(),
            refresh,
            data,
        })
    }

    /// 복구에 사용하는 읽기 전용 등록·해제 정보
    /// 검증은 생성자에서 수행
    pub fn action(&self) -> SubscriptionAction {
        self.trnm
    }

    /// 요청에 입력한 숫자 그룹 식별자
    pub fn group(&self) -> &str {
        &self.grp_no
    }

    /// 요청에서 선택한 기존 그룹 교체·유지 방식
    pub fn refresh_mode(&self) -> RefreshMode {
        self.refresh
    }

    /// 문서에 명시된 항목별 형식 보존
    /// 서로 다른 형식을 합치지 않고 특정 종목만 제거할 수 있도록 미국 종목 객체를 하나씩 분리
    pub fn atomic_entries(&self) -> Vec<SubscriptionEntry> {
        self.data
            .iter()
            .flat_map(|entry| match &entry.item {
                Some(RegistrationElements::Us(items)) => items
                    .iter()
                    .map(|item| SubscriptionEntry {
                        item: Some(RegistrationElements::Us(vec![item.clone()])),
                        types: entry.types.clone(),
                    })
                    .collect(),
                _ => vec![entry.clone()],
            })
            .collect()
    }
}

fn validate_group(group: &str, data: &[SubscriptionEntry]) -> Result<(), ClientError> {
    if group.is_empty() || !group.bytes().all(|b| b.is_ascii_digit()) || data.is_empty() {
        return Err(ClientError::InvalidRequest("invalid realtime group/data"));
    }

    // 미국 피드만 등록하는 그룹에는 길이 제한 없음
    if group.len() > DOMESTIC_GROUP_MAX_BYTES
        && data.iter().flat_map(|entry| &entry.types).any(|api| {
            !matches!(
                api,
                RealtimeType::UsOrderConfirmation
                    | RealtimeType::UsExecution
                    | RealtimeType::UsTradePrice
                    | RealtimeType::UsOrderBook
            )
        })
    {
        return Err(ClientError::InvalidRequest(GROUP_TOO_LONG));
    }
    Ok(())
}

/// REG/REMOVE 확인 응답 필드
/// 결과 코드가 없으면 타입 디코딩 실패
///
/// * [`00`](https://openapi.kiwoom.com/guide/apiGuideContents/14/00) 국내 주문·체결
/// * [`04`](https://openapi.kiwoom.com/guide/apiGuideContents/14/04) 국내 잔고
/// * [`0A`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0A) 주식 기세
/// * [`0B`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0B) 주식 체결
/// * [`0C`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0C) 주식 우선호가
/// * [`0D`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0D) 주식 호가 잔량
/// * [`0E`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0E) 주식 시간외 호가
/// * [`0F`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0F) 당일 주식 거래원
/// * [`0G`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0G) ETF 순자산가치
/// * [`0H`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0H) 주식 예상 체결
/// * [`0I`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0I) 국제 금 환산 가격
/// * [`0J`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0J) 업종 지수
/// * [`0U`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0U) 업종 등락
/// * [`0g`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0g) 주식 종목 정보
/// * [`0m`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0m) ELW 이론가
/// * [`0s`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0s) 장 시작 시간
/// * [`0u`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0u) ELW 지표
/// * [`0w`](https://openapi.kiwoom.com/guide/apiGuideContents/14/0w) 종목별 프로그램 매매
/// * [`1h`](https://openapi.kiwoom.com/guide/apiGuideContents/14/1h) 변동성 완화장치 발동·해제
/// * [`F4`](https://openapi.kiwoom.com/guide/apiGuideContents/40/F4) 미국 주식 주문 확인
/// * [`F5`](https://openapi.kiwoom.com/guide/apiGuideContents/40/F5) 미국 주식 체결
/// * [`FE`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FE) 미국 주식 체결가
/// * [`FT`](https://openapi.kiwoom.com/guide/apiGuideContents/40/FT) 미국 주식 10단계 호가
#[derive(Debug, Clone, Serialize, Deserialize)]
#[non_exhaustive]
pub struct RegistrationAcknowledgement {
    /// 증권사의 필수 결과 코드
    /// 코드가 0인지는 세션·복구 계층에서 확인
    pub return_code: i64,

    /// 증권사가 반환한 서비스 이름
    pub trnm: String,

    /// 증권사의 선택적 결과 메시지
    #[serde(skip_serializing_if = "Option::is_none")]
    pub return_msg: Option<String>,

    /// 알려진 필드 이외의 확인 응답 JSON 값
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

impl Sealed for RealtimeSubscription {}

impl WsRequest for RealtimeSubscription {
    type Response = RegistrationAcknowledgement;

    fn api_id(&self) -> &'static str {
        self.data
            .first()
            .and_then(|e| e.types.first())
            .map_or("", |api| api.api_id())
    }

    fn expected_services(&self) -> &'static [&'static str] {
        match self.trnm {
            SubscriptionAction::Register => &["REG"],
            SubscriptionAction::Remove => &["REMOVE"],
        }
    }

    fn validate(&self) -> Result<(), ClientError> {
        validate_group(&self.grp_no, &self.data)
    }
}
