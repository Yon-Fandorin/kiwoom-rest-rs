//! 출력에서 가려지는 비밀 문자열

use std::fmt;

use serde::{Deserialize, Serialize};

/// 전송 시 직렬화할 수 있으며 `Debug` 출력에서는 값을 가리는 비밀 문자열
///
/// 직렬화와 [`Secret::expose`]는 원문을 반환하므로 호출자가 출력·보관 범위를 관리해야 함
#[derive(Clone, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(String);

impl Secret {
    /// 호출자가 제공한 비밀 문자열 보관
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// 인증 헤더 등에 명시적으로 사용할 비밀 원문의 참조 반환
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("[REDACTED]")
    }
}
