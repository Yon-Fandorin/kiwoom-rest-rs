use rustls::{
    ServerConfig,
    client::{WebPkiServerVerifier, danger::ServerCertVerifier},
    pki_types::{CertificateDer, PrivateKeyDer, ServerName, UnixTime, pem::PemObject},
};
use tokio_rustls::TlsAcceptor;

use super::*;

// 시험 CA가 서명한 두 서버 인증서가 같은 서버 키를 사용
// CA 개인 키는 보관하지 않으므로 교체할 때는 CA와 서버 인증서를 함께 새로 생성
const CA: &[u8] = include_bytes!("fixtures/ca.pem");
pub const SERVER: &[u8] = include_bytes!("fixtures/server.pem");
pub const OTHER_SERVER: &[u8] = include_bytes!("fixtures/other.pem");
const SERVER_KEY: &[u8] = include_bytes!("fixtures/server.key");

fn test_roots() -> RootCertStore {
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_slice(CA).unwrap())
        .unwrap();
    roots
}

pub fn trusted() -> ClientConfig {
    with_roots(test_roots()).unwrap()
}

#[test]
fn builtin_roots_and_test_certificates_are_distinct() {
    let roots = test_roots();
    let builtin = builtin_roots();
    assert_eq!(builtin.len(), webpki_roots::TLS_SERVER_ROOTS.len());
    assert!(builtin.roots == webpki_roots::TLS_SERVER_ROOTS);

    // 다른 서버 인증서도 자체 DNS 이름으로 검증하면 시험 CA까지 신뢰 경로가 유효함
    WebPkiServerVerifier::builder_with_provider(Arc::new(roots), ring_provider())
        .build()
        .unwrap()
        .verify_server_cert(
            &CertificateDer::from_pem_slice(OTHER_SERVER).unwrap(),
            &[],
            &ServerName::try_from("other.invalid").unwrap(),
            &[],
            UnixTime::now(),
        )
        .unwrap();
}

pub fn tls_acceptor(certificate: &[u8]) -> TlsAcceptor {
    let config = ServerConfig::builder_with_provider(ring_provider())
        .with_safe_default_protocol_versions()
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from_pem_slice(certificate).unwrap()],
            PrivateKeyDer::from_pem_slice(SERVER_KEY).unwrap(),
        )
        .unwrap();
    TlsAcceptor::from(Arc::new(config))
}
