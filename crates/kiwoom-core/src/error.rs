//! 요청 검증부터 브로커 응답까지 공유하는 오류

/// 요청 검증, 전송, 브로커 응답과 실행 정책에서 발생한 오류
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum ClientError {
    /// 요청 입력 또는 클라이언트 제한이 유효하지 않음
    #[error("invalid request: {0}")]
    InvalidRequest(&'static str),

    /// HTTP 또는 WebSocket 전송 실패
    /// 금융 변경의 서버 처리 여부는 이 오류만으로 판단할 수 없음
    #[error("transport failure")]
    Transport,

    /// HTTP 실패 상태와 해석 가능한 서버 재시도 대기 시간
    #[error("HTTP status {status}; retry-after seconds: {retry_after:?}")]
    Http {
        /// 2xx 응답 본문의 거절 판정을 반영할 수 있는 HTTP 상태 코드
        status: u16,

        /// `Retry-After`를 초 단위로 해석한 값
        retry_after: Option<u64>,
    },

    /// HTTP 응답 또는 WebSocket 메시지에 포함된 0이 아닌 브로커 결과 코드
    #[error("broker returned code {return_code}, detail {detail_code:?}")]
    Api {
        /// 브로커 응답에서 받은 처리 결과 코드
        return_code: i64,
        /// 결과 메시지의 `[1234:` 또는 `CODE=1234` 형태에서 읽은 네 자리 코드, 찾지 못하면 `None`
        detail_code: Option<i64>,
    },

    /// 응답 형식, 연속 조회 정보 또는 세션 상태가 호출 조건에 맞지 않음
    /// 금융 변경 전송 후 응답을 해석할 수 없으면 서버 처리 여부를 별도로 확인해야 함
    #[error("protocol error: {0}")]
    Protocol(&'static str),

    /// 페이지 상한에 도달하여 전체 결과로 반환할 수 없음
    #[error("pagination exceeded configured page limit")]
    PageLimit,

    /// 이 요청에 유효한 금융 변경 실행 권한이 없음
    /// 정책이 실행을 차단하거나 요청 복제본에 원본의 실행 권한이 없을 때 발생
    /// 이 오류만으로는 원본 요청의 전송 여부를 알 수 없음
    #[error("financial mutations are disabled")]
    WritesDisabled,

    /// 검증된 typed 계약이나 정확한 API·경로 조합이 없음
    #[error("unsupported API: no verified typed contract")]
    UnsupportedApi,
}

impl ClientError {
    /// 원문을 보관하지 않고 브로커 결과 코드와 선택적 상세 코드만 기록
    pub fn api(return_code: i64, return_msg: Option<&str>) -> Self {
        Self::Api {
            return_code,
            detail_code: return_msg.and_then(detail),
        }
    }
}

// 토큰 거절 시 REST 응답에서 [8005:...], WebSocket LOGIN 메시지에서 CODE=8005 관찰
fn detail(message: &str) -> Option<i64> {
    let word = |ch: char| ch.is_alphanumeric() || matches!(ch, '_' | '.');
    message
        .match_indices(['[', 'C'])
        .find_map(|(index, marker)| {
            let tail = &message[index..];
            let value = match marker {
                "[" => &tail[1..],
                _ if message[..index].ends_with(word) => return None,
                _ => tail.strip_prefix("CODE=")?,
            };
            let (digits, rest) = value.split_at_checked(4)?;
            if !digits.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            match marker {
                "[" if !rest.starts_with(':') => None,
                "C" if rest.starts_with(word) => None,
                _ => digits.parse().ok(),
            }
        })
}
