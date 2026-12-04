//! Test PKI (generated in a temp dir at run time; no key is ever committed).
use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, KeyPair,
    KeyUsagePurpose,
};
use rustls::RootCertStore;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName};
use rustls::server::WebPkiClientVerifier;
use std::path::Path;
use std::sync::Arc;
use tokio_rustls::{TlsAcceptor, TlsConnector};

pub struct Ident {
    pub cert: Vec<u8>,
    pub key: Vec<u8>,
}
pub struct Pki {
    pub ca: Vec<u8>,
    pub server: Ident,
    pub client: Ident,
}

fn ca_params(cn: &str) -> CertificateParams {
    let mut p = CertificateParams::new(Vec::<String>::new()).unwrap();
    p.distinguished_name.push(DnType::CommonName, cn);
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    p.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    p
}

fn leaf(
    cn: &str,
    sans: Vec<String>,
    eku: ExtendedKeyUsagePurpose,
    ca: &rcgen::Issuer<'_, KeyPair>,
) -> Ident {
    let mut p = CertificateParams::new(sans).unwrap();
    p.distinguished_name.push(DnType::CommonName, cn);
    p.extended_key_usages = vec![eku];
    let key = KeyPair::generate().unwrap();
    let cert = p.signed_by(&key, ca).unwrap();
    Ident {
        cert: cert.der().to_vec(),
        key: key.serialize_der(),
    }
}

/// CA + server (127.0.0.1/localhost) + trusted client.
pub fn gen_pki() -> Pki {
    let ca_key = KeyPair::generate().unwrap();
    let ca_cert = ca_params("emza-p10-test-ca").self_signed(&ca_key).unwrap();
    let issuer = rcgen::Issuer::new(ca_params("emza-p10-test-ca"), ca_key);
    Pki {
        ca: ca_cert.der().to_vec(),
        server: leaf(
            "p10-daemon",
            vec!["localhost".into(), "127.0.0.1".into()],
            ExtendedKeyUsagePurpose::ServerAuth,
            &issuer,
        ),
        client: leaf(
            "p10-ui-client",
            vec![],
            ExtendedKeyUsagePurpose::ClientAuth,
            &issuer,
        ),
    }
}

/// A client cert from a different, untrusted CA (self-signed chain) — must be rejected.
pub fn gen_rogue_client() -> Ident {
    let k = KeyPair::generate().unwrap();
    let issuer = rcgen::Issuer::new(ca_params("rogue-ca"), k);
    leaf(
        "rogue-client",
        vec![],
        ExtendedKeyUsagePurpose::ClientAuth,
        &issuer,
    )
}

#[cfg(unix)]
fn write_secret(p: &Path, b: &[u8]) {
    use std::io::Write;
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .mode(0o600)
        .open(p)
        .unwrap();
    f.write_all(b).unwrap();
}

pub fn write_pki(dir: &Path, pki: &Pki) {
    std::fs::write(dir.join("ca.der"), &pki.ca).unwrap();
    std::fs::write(dir.join("server.der"), &pki.server.cert).unwrap();
    write_secret(&dir.join("server.key.der"), &pki.server.key);
    std::fs::write(dir.join("client.der"), &pki.client.cert).unwrap();
    write_secret(&dir.join("client.key.der"), &pki.client.key);
}

pub fn read_ident(dir: &Path, name: &str) -> Ident {
    Ident {
        cert: std::fs::read(dir.join(format!("{name}.der"))).unwrap(),
        key: std::fs::read(dir.join(format!("{name}.key.der"))).unwrap(),
    }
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

pub fn acceptor(ca: &[u8], server: &Ident) -> TlsAcceptor {
    let verifier = WebPkiClientVerifier::builder_with_provider(Arc::new(roots(ca)), provider())
        .build()
        .unwrap(); // client auth mandatory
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

/// `client = None` models a client without a certificate.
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
