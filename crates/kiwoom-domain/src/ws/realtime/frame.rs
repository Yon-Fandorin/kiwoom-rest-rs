//! REAL 프레임 구조 검증과 항목·프레임 원문 보존
//! FID 값에 적용할 계약은 페이로드 모듈에서 선택

use serde::Deserialize;
use serde_json::Value;

use super::payloads::{RealtimePayload, decode_payload};
use crate::ClientError;

/// 단일 REAL 항목의 선택적 메타데이터, FID 페이로드와 원문 JSON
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
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct RealtimeItem {
    /// 선택적 피드 ID
    /// `F5` 표에서 `type`과 `name` 설명이 뒤바뀐 것으로 보여 다른 피드처럼 `type`을 ID로 해석
    /// 알 수 없는 ID도 원문 그대로 보존
    pub api_id: Option<String>,

    /// 증권사가 반환한 선택적 피드 이름
    pub name: Option<String>,

    /// 증권사가 반환한 선택적 종목 문자열
    pub item: Option<String>,

    /// 공개 응답의 필드명 `stexTp` 유지
    /// 요청의 필드명은 `stex_tp`
    pub stex_tp: Option<String>,

    /// 국내 표의 `List<Map>` 표기와 달리 설명과 FID 구조에 따라 알려진 피드의 값은 객체로만 해석
    /// 누락되거나 null이면 `None`
    pub values: Option<RealtimePayload>,

    /// 알려진 필드와 알 수 없는 필드를 모두 포함하는 항목 JSON
    pub raw: Value,
}

/// REAL 프레임의 항목과 전체 JSON·입력 텍스트
///
/// `Debug` 출력에 계좌번호와 거래 내역이 포함될 수 있으므로 로그에 남길 때 주의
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
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct RealtimeFrame {
    /// `data`가 누락되거나 null이면 `None`
    /// 빈 배열이면 빈 목록
    pub data: Option<Vec<RealtimeItem>>,

    /// 프레임 전체 JSON 값
    /// 원문의 공백과 키 순서는 `raw_text`에서 확인
    pub raw: Value,

    /// JSON 공백과 키 순서를 포함해 전달받은 원문 텍스트
    pub raw_text: String,
}

#[derive(Deserialize)]
struct ItemEnvelope {
    #[serde(rename = "type")]
    api_id: Option<String>,
    name: Option<String>,
    item: Option<String>,
    #[serde(rename = "stexTp")]
    stex_tp: Option<String>,
    values: Option<Value>,
}

/// REAL 데이터만 디코딩
/// 세션의 LOGIN·PING·확인 응답은 WebSocket 계층에서 처리
/// 직접 호출하면 세션의 프레임 크기 제한이 적용되지 않음
///
/// # Errors
///
/// - 유효한 JSON이 아니거나 `trnm`이 `REAL`이 아니거나 반환된 `return_code`가 정수 0이 아니면 거부
/// - `data`가 생략·null 이외의 값일 때 객체 배열이 아니거나 항목의 메타데이터 또는 알려진 피드의
///   FID를 해석할 수 없어도 거부
pub fn decode_realtime(raw: &str) -> Result<RealtimeFrame, ClientError> {
    let value: Value =
        serde_json::from_str(raw).map_err(|_| ClientError::Protocol("invalid realtime JSON"))?;
    if value.get("trnm").and_then(Value::as_str) != Some("REAL") {
        return Err(ClientError::Protocol("expected REAL service"));
    }
    if let Some(code) = value.get("return_code") {
        let code = code
            .as_i64()
            .ok_or(ClientError::Protocol("invalid realtime return_code"))?;
        if code != 0 {
            return Err(ClientError::api(code, value["return_msg"].as_str()));
        }
    }
    let data = match value.get("data") {
        None | Some(Value::Null) => None,
        Some(v) => {
            let array = v
                .as_array()
                .ok_or(ClientError::Protocol("invalid realtime data array"))?;
            Some(array.iter().map(decode_item).collect::<Result<_, _>>()?)
        },
    };
    Ok(RealtimeFrame {
        data,
        raw: value,
        raw_text: raw.into(),
    })
}

fn decode_item(raw_item: &Value) -> Result<RealtimeItem, ClientError> {
    if !raw_item.is_object() {
        return Err(ClientError::Protocol("invalid realtime envelope"));
    }
    let envelope: ItemEnvelope = serde_json::from_value(raw_item.clone())
        .map_err(|_| ClientError::Protocol("invalid realtime envelope"))?;
    let values = envelope
        .values
        .map(|v| decode_payload(envelope.api_id.as_deref(), v))
        .transpose()?;
    Ok(RealtimeItem {
        api_id: envelope.api_id,
        name: envelope.name,
        item: envelope.item,
        stex_tp: envelope.stex_tp,
        values,
        raw: raw_item.clone(),
    })
}
