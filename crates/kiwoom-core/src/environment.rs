//! 연결 대상 서버 구분

/// 명시적으로 연결을 허용할 키움 API 환경
#[derive(Debug, Clone, Copy)]
pub enum Environment {
    /// 실계좌 API 서버
    Production,

    /// 모의투자 API 서버
    Sandbox,
}
