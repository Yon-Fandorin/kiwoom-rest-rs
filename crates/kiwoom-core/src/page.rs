//! 조회와 금융 변경에 공통으로 쓰는 HTTP 응답

use std::collections::BTreeMap;

/// 타입으로 해석한 응답과 원본 JSON·연속 조회 헤더를 함께 보존
///
/// `Debug` 출력에 계좌번호와 거래 내역이 포함될 수 있으므로 로그에 남길 때 주의
#[derive(Debug, Clone)]
#[non_exhaustive]
pub struct Page<T> {
    /// 이 페이지의 JSON 본문을 API별 응답 타입으로 해석한 값
    pub typed: T,
    /// 타입에 선언되지 않은 필드까지 포함한 이 페이지의 전체 JSON 본문
    pub raw: serde_json::Value,

    /// 연속 조회와 API 식별에 쓰는 헤더만 이름을 소문자로 통일하고 값은 그대로 보존
    pub response_headers: BTreeMap<String, String>,
}

impl<T> Page<T> {
    /// 해석한 값과 원본 JSON, 응답 헤더로 페이지 생성 (모의 응답에도 사용 가능)
    ///
    /// 헤더 이름을 그대로 저장하므로 호출자가 소문자로 전달해야 함
    pub fn new(
        typed: T,
        raw: serde_json::Value,
        response_headers: BTreeMap<String, String>,
    ) -> Self {
        Self {
            typed,
            raw,
            response_headers,
        }
    }
}
