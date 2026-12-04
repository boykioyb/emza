//! Test PKI generated at run time in a private temp dir. The CA key never touches disk.
use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair,
    KeyUsagePurpose,
};
use rustls::RootCertStore;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::server::WebPkiClientVerifier;
use std::sync::Arc;
use tokio_rustls::{TlsAcceptor, TlsConnector};

pub struct Ident {
    pub cert: Vec<u8>,
    pub key: Vec<u8>,
}

pub struct Ca {
    pub cert_der: Vec<u8>,
    issuer: Issuer<'static, KeyPair>,
}

fn ca_params(cn: &str) -> CertificateParams {
    let mut p = CertificateParams::new(Vec::<String>::new()).unwrap();
    p.distinguished_name.push(DnType::CommonName, cn);
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    p.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    p
}

impl Ca {
    pub fn new(cn: &str) -> Ca {
        let key = KeyPair::generate().unwrap();
        let cert = ca_params(cn).self_signed(&key).unwrap();
        Ca {
            cert_der: cert.der().to_vec(),
            issuer: Issuer::new(ca_params(cn), key),
        }
    }
    pub fn issue(&self, cn: &str, sans: Vec<String>, eku: ExtendedKeyUsagePurpose) -> Ident {
        let mut p = CertificateParams::new(sans).unwrap();
        p.distinguished_name.push(DnType::CommonName, cn);
        p.extended_key_usages = vec![eku];
        let key = KeyPair::generate().unwrap();
        let cert = p.signed_by(&key, &self.issuer).unwrap();
        Ident {
            cert: cert.der().to_vec(),
            key: key.serialize_der(),
        }
    }
}

pub fn server_ident(ca: &Ca) -> Ident {
    ca.issue(
        "p11-control",
        vec!["localhost".into(), "127.0.0.1".into()],
        ExtendedKeyUsagePurpose::ServerAuth,
    )
}

pub fn node_ident(ca: &Ca, name: &str) -> Ident {
    ca.issue(name, vec![], ExtendedKeyUsagePurpose::ClientAuth)
}

/// Client cert from an unrelated CA: must be rejected at the handshake.
pub fn rogue_ident() -> Ident {
    node_ident(&Ca::new("rogue-ca"), "rogue-node")
}

fn provider() -> Arc<rustls::crypto::CryptoProvider> {
    Arc::new(rustls::crypto::ring::default_provider())
}
fn roots(ca: &[u8]) -> RootCertStore {
    let mut r = RootCertStore::empty();
    r.add(CertificateDer::from(ca.to_vec())).unwrap();
    r
}
fn key_der(k: &[u8]) -> PrivateKeyDer<'static> {
    PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(k.to_vec()))
}

/// mTLS acceptor: client certificate is mandatory.
pub fn acceptor_mtls(ca: &[u8], server: &Ident) -> TlsAcceptor {
    let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots(ca)), provider())
        .build()
        .unwrap();
    let cfg = rustls::ServerConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_client_cert_verifier(verifier)
        .with_single_cert(
            vec![CertificateDer::from(server.cert.clone())],
            key_der(&server.key),
        )
        .unwrap();
    TlsAcceptor::from(Arc::new(cfg))
}

/// Enrollment acceptor: server-auth only (the node has no certificate yet).
pub fn acceptor_enroll(server: &Ident) -> TlsAcceptor {
    let cfg = rustls::ServerConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(server.cert.clone())],
            key_der(&server.key),
        )
        .unwrap();
    TlsAcceptor::from(Arc::new(cfg))
}

pub fn connector(ca: &[u8], client: Option<&Ident>) -> TlsConnector {
    let b = rustls::ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_root_certificates(roots(ca));
    let cfg = match client {
        Some(c) => b
            .with_client_auth_cert(vec![CertificateDer::from(c.cert.clone())], key_der(&c.key))
            .unwrap(),
        None => b.with_no_client_auth(),
    };
    TlsConnector::from(Arc::new(cfg))
}

pub fn server_name() -> ServerName<'static> {
    ServerName::try_from("localhost").unwrap()
}
