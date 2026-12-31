//! HTTP와 WebSocket 서버 검증에 쓸 내장 신뢰 목록과 rustls provider 선택

use std::sync::Arc;

use kiwoom_core::ClientError;
use rustls::{
    ClientConfig, RootCertStore,
    crypto::{CryptoProvider, ring},
};

/// 내장 webpki-roots 인증서 목록만 신뢰하는 클라이언트 설정
///
/// # Errors
///
/// 선택한 provider로 기본 TLS 설정을 만들 수 없으면 `Transport` 반환
pub fn client_config() -> Result<ClientConfig, ClientError> {
    with_roots(builtin_roots())
}

fn builtin_roots() -> RootCertStore {
    let mut roots = RootCertStore::empty();
    roots.extend(webpki_roots::TLS_SERVER_ROOTS.iter().cloned());
    roots
}

fn with_roots(roots: RootCertStore) -> Result<ClientConfig, ClientError> {
    // 앱이 설치한 기본 provider를 우선하고, 없으면 전역에 설치하지 않고 ring 사용
    let provider = CryptoProvider::get_default()
        .cloned()
        .unwrap_or_else(ring_provider);
    let config = ClientConfig::builder_with_provider(provider)
        .with_safe_default_protocol_versions()
        .map_err(|_| ClientError::Transport)?
        .with_root_certificates(roots)
        .with_no_client_auth();

    Ok(config)
}

#[expect(
    deprecated,
    reason = "앱 기본값이 없으면 양자 내성 키 교환 미지원을 감수하고 전역 설치 없이 ring 사용"
)]
fn ring_provider() -> Arc<CryptoProvider> {
    Arc::new(ring::default_provider())
}

#[cfg(test)]
pub mod tests;
