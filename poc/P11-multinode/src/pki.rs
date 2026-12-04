//! Control-plane PKI (test only; everything is generated at run time, nothing committed) and
//! the revocation-aware client-cert verifier.
use rcgen::{
    BasicConstraints, CertificateParams, DnType, ExtendedKeyUsagePurpose, IsCa, Issuer, KeyPair,
    KeyUsagePurpose,
};
use rustls::client::danger::HandshakeSignatureValid;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime};
use rustls::server::WebPkiClientVerifier;
use rustls::server::danger::{ClientCertVerified, ClientCertVerifier};
use rustls::{DigitallySignedStruct, DistinguishedName, RootCertStore, SignatureScheme};
use std::collections::HashSet;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use tokio_rustls::{TlsAcceptor, TlsConnector};

pub fn now_ns() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos() as u64
}

fn ca_params() -> CertificateParams {
    let mut p = CertificateParams::new(Vec::<String>::new()).unwrap();
    p.distinguished_name
        .push(DnType::CommonName, "emza-p11-test-ca");
    p.is_ca = IsCa::Ca(BasicConstraints::Unconstrained);
    p.key_usages = vec![KeyUsagePurpose::KeyCertSign, KeyUsagePurpose::CrlSign];
    p
}

pub struct Ca {
    pub cert_der: Vec<u8>,
    issuer: Issuer<'static, KeyPair>,
}
pub struct Ident {
    pub cert: Vec<u8>,
    pub key: Vec<u8>,
}

impl Ca {
    pub fn generate() -> Ca {
        let k = KeyPair::generate().unwrap();
        let cert = ca_params().self_signed(&k).unwrap();
        Ca {
            cert_der: cert.der().to_vec(),
            issuer: Issuer::new(ca_params(), k),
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

/// Client cert signed by a CA the control plane does not trust.
pub fn rogue_client(cn: &str) -> Ident {
    Ca::generate().issue(cn, vec![], ExtendedKeyUsagePurpose::ClientAuth)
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

/// Revocation list (exact cert DER match) + evidence timestamps. Checked in the TLS handshake and per request.
#[derive(Debug, Default)]
pub struct Revocation {
    revoked: RwLock<HashSet<Vec<u8>>>,
    pub revoke_ts_ns: AtomicU64,
    pub first_reject_ns: AtomicU64,
    pub handshake_rejected: AtomicU64,
}
impl Revocation {
    pub fn revoke(&self, cert: &[u8]) -> u64 {
        let ts = now_ns();
        self.revoked.write().unwrap().insert(cert.to_vec());
        let _ = self
            .revoke_ts_ns
            .compare_exchange(0, ts, Ordering::SeqCst, Ordering::SeqCst);
        ts
    }
    pub fn is_revoked(&self, cert: &[u8]) -> bool {
        self.revoked.read().unwrap().contains(cert)
    }
    pub fn note_reject(&self) {
        let _ =
            self.first_reject_ns
                .compare_exchange(0, now_ns(), Ordering::SeqCst, Ordering::SeqCst);
    }
}

#[derive(Debug)]
struct Revoking {
    inner: Arc<dyn ClientCertVerifier>,
    rev: Arc<Revocation>,
}
impl ClientCertVerifier for Revoking {
    fn offer_client_auth(&self) -> bool {
        true
    }
    fn client_auth_mandatory(&self) -> bool {
        true
    }
    fn root_hint_subjects(&self) -> &[DistinguishedName] {
        self.inner.root_hint_subjects()
    }
    fn verify_client_cert(
        &self,
        end_entity: &CertificateDer<'_>,
        intermediates: &[CertificateDer<'_>],
        now: UnixTime,
    ) -> Result<ClientCertVerified, rustls::Error> {
        if self.rev.is_revoked(end_entity.as_ref()) {
            // only count a post-revoke reject once revoke_ts is set (it always is if the cert is in the set)
            if self.rev.revoke_ts_ns.load(Ordering::SeqCst) != 0 {
                self.rev.note_reject();
            }
            return Err(rustls::Error::InvalidCertificate(
                rustls::CertificateError::Revoked,
            ));
        }
        self.inner
            .verify_client_cert(end_entity, intermediates, now)
    }
    fn verify_tls12_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls12_signature(m, c, d)
    }
    fn verify_tls13_signature(
        &self,
        m: &[u8],
        c: &CertificateDer<'_>,
        d: &DigitallySignedStruct,
    ) -> Result<HandshakeSignatureValid, rustls::Error> {
        self.inner.verify_tls13_signature(m, c, d)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
        self.inner.supported_verify_schemes()
    }
}

/// mTLS acceptor for the node channel: TLS 1.3, client cert mandatory, revocation-aware.
pub fn node_acceptor(ca: &[u8], server: &Ident, rev: Arc<Revocation>) -> TlsAcceptor {
    let inner = WebPkiClientVerifier::builder_with_provider(Arc::new(roots(ca)), provider())
        .build()
        .unwrap();
    let verifier = Arc::new(Revoking { inner, rev });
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

/// Enrollment acceptor: server auth only (the node has no certificate yet).
pub fn enroll_acceptor(server: &Ident) -> TlsAcceptor {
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
    try_connector(ca, client).expect("connector")
}

/// Same as `connector` but reports a bad CA / client cert / key instead of panicking (node config check, exit 78).
pub fn try_connector(ca: &[u8], client: Option<&Ident>) -> Result<TlsConnector, String> {
    let mut r = RootCertStore::empty();
    r.add(CertificateDer::from(ca.to_vec()))
        .map_err(|e| format!("ca: {e}"))?;
    let b = rustls::ClientConfig::builder_with_provider(provider())
        .with_protocol_versions(&[&rustls::version::TLS13])
        .map_err(|e| e.to_string())?
        .with_root_certificates(r);
    let cfg = match client {
        Some(c) => b
            .with_client_auth_cert(vec![CertificateDer::from(c.cert.clone())], key_der(&c.key))
            .map_err(|e| format!("identity: {e}"))?,
        None => b.with_no_client_auth(),
    };
    Ok(TlsConnector::from(Arc::new(cfg)))
}

/// True if the io error carries the TLS alert "certificate revoked" sent by the control plane.
pub fn is_revoked_alert(e: &std::io::Error) -> bool {
    matches!(
        e.get_ref().and_then(|i| i.downcast_ref::<rustls::Error>()),
        Some(rustls::Error::AlertReceived(
            rustls::AlertDescription::CertificateRevoked
        ))
    )
}

/// `n` random bytes from the OS (`/dev/urandom`), hex encoded. Used for enrollment tokens.
pub fn rand_hex(n: usize) -> String {
    use std::io::Read;
    let mut b = vec![0u8; n];
    std::fs::File::open("/dev/urandom")
        .and_then(|mut f| f.read_exact(&mut b))
        .expect("/dev/urandom");
    b.iter().map(|x| format!("{x:02x}")).collect()
}
pub fn server_name() -> ServerName<'static> {
    ServerName::try_from("localhost").unwrap()
}
