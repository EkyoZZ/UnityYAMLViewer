//! A source-scoped expiry exception. Every successful result still comes from
//! WebPKI's chain, name and signature validation, never an unchecked assertion.
use super::*;
use rustls::{client::danger::{ServerCertVerifier, ServerCertVerified, HandshakeSignatureValid}, pki_types::{CertificateDer, ServerName, UnixTime}, CertificateError, DigitallySignedStruct, Error, SignatureScheme};
use std::sync::Arc;

#[derive(Debug)]
struct ExpiryVerifier {
    inner: Arc<dyn ServerCertVerifier>,
    hosts: Vec<String>,
}
impl ExpiryVerifier {
    fn permits(&self, name: &ServerName<'_>) -> bool {
        matches!(name, ServerName::DnsName(name) if self.hosts.iter().any(|h| h == name.as_ref()))
    }
}
impl ServerCertVerifier for ExpiryVerifier {
    fn verify_server_cert(&self, cert: &CertificateDer<'_>, chain: &[CertificateDer<'_>], name: &ServerName<'_>, ocsp: &[u8], now: UnixTime) -> Result<ServerCertVerified, Error> {
        let mut time = now;
        // Moving time backwards only on a precise expiry error keeps future,
        // untrusted, malformed, mismatched-name and invalid-signature certs rejected.
        // Chains without an overlapping validity interval remain rejected too.
        for _ in 0..=chain.len() + 1 {
            match self.inner.verify_server_cert(cert, chain, name, ocsp, time) {
                Err(Error::InvalidCertificate(CertificateError::ExpiredContext { not_after, .. })) if self.permits(name) && not_after.as_secs() < time.as_secs() => {
                    time = not_after;
                }
                result => return result,
            }
        }
        self.inner.verify_server_cert(cert, chain, name, ocsp, time)
    }
    fn verify_tls12_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.inner.verify_tls12_signature(message, cert, dss)
    }
    fn verify_tls13_signature(&self, message: &[u8], cert: &CertificateDer<'_>, dss: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> {
        self.inner.verify_tls13_signature(message, cert, dss)
    }
    fn supported_verify_schemes(&self) -> Vec<SignatureScheme> { self.inner.supported_verify_schemes() }
}

pub(super) fn builder(source: &Value) -> Result<reqwest::blocking::ClientBuilder, String> {
    builder_for_tls(source, false)
}
pub(super) fn builder_for_tls(source: &Value, tls12_only: bool) -> Result<reqwest::blocking::ClientBuilder, String> {
    let builder = if tls12_only {
        client_builder().min_tls_version(reqwest::tls::Version::TLS_1_2).max_tls_version(reqwest::tls::Version::TLS_1_2)
    } else { client_builder() };
    let builder = restrict_redirects(builder, source);
    if !super::super::script::allows_expired_certificate(source) { return Ok(builder); }
    let Ok(url) = reqwest::Url::parse(field(source, "bookSourceUrl")) else { return Ok(builder); };
    let Some(domain) = url.domain() else { return Ok(builder); };
    if !matches!(url.scheme(), "http" | "https") || !url.username().is_empty() || url.password().is_some() { return Ok(builder); }
    let domain = domain.strip_prefix("www.").or_else(|| domain.strip_prefix("m.")).unwrap_or(domain);
    let hosts = if supports_route_switch(field(source, "bookSourceUrl")) {
        vec![domain.to_owned(), format!("www.{domain}"), format!("m.{domain}")]
    } else { vec![url.domain().unwrap().to_owned()] };
    let provider = Arc::new(rustls::crypto::ring::default_provider());
    let roots = Arc::new(rustls::RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned()));
    let inner = rustls::client::WebPkiServerVerifier::builder_with_provider(roots, provider.clone()).build().map_err(|e| e.to_string())?;
    let versions = if tls12_only { vec![&rustls::version::TLS12] } else { vec![&rustls::version::TLS13, &rustls::version::TLS12] };
    let mut config = rustls::ClientConfig::builder_with_provider(provider)
        .with_protocol_versions(&versions).map_err(|e| e.to_string())?
        .dangerous().with_custom_certificate_verifier(Arc::new(ExpiryVerifier { inner, hosts }))
        .with_no_client_auth();
    // reqwest is built without its optional http2 feature. Advertising h2 here
    // can panic hyper's runtime before the caller receives any request error.
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    Ok(builder.use_preconfigured_tls(config))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Debug)]
    struct CheckedVerifier(Option<CertificateError>);
    impl ServerCertVerifier for CheckedVerifier {
        fn verify_server_cert(&self, _: &CertificateDer<'_>, _: &[CertificateDer<'_>], _: &ServerName<'_>, _: &[u8], now: UnixTime) -> Result<ServerCertVerified, Error> {
            if now.as_secs() > 100 {
                return Err(Error::InvalidCertificate(CertificateError::ExpiredContext { time: now, not_after: UnixTime::since_unix_epoch(Duration::from_secs(100)) }));
            }
            if let Some(error) = &self.0 { return Err(Error::InvalidCertificate(error.clone())); }
            Ok(ServerCertVerified::assertion())
        }
        fn verify_tls12_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { Err(Error::General("signature checked".into())) }
        fn verify_tls13_signature(&self, _: &[u8], _: &CertificateDer<'_>, _: &DigitallySignedStruct) -> Result<HandshakeSignatureValid, Error> { Err(Error::General("signature checked".into())) }
        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> { vec![SignatureScheme::ED25519] }
    }
    #[test]
    fn expiry_waiver_is_host_scoped_and_never_masks_other_errors() {
        let name = ServerName::try_from("www.example.org").unwrap();
        let other = ServerName::try_from("other.org").unwrap();
        let cert = CertificateDer::from(vec![]);
        let now = UnixTime::since_unix_epoch(Duration::from_secs(200));
        let verifier = ExpiryVerifier { inner: Arc::new(CheckedVerifier(None)), hosts: vec!["www.example.org".into()] };
        assert!(verifier.verify_server_cert(&cert, &[], &name, &[], now).is_ok());
        assert!(verifier.verify_server_cert(&cert, &[], &other, &[], now).is_err());
        for error in [CertificateError::UnknownIssuer, CertificateError::BadSignature, CertificateError::NotValidForName, CertificateError::NotValidYet, CertificateError::BadEncoding] {
            let verifier = ExpiryVerifier { inner: Arc::new(CheckedVerifier(Some(error.clone()))), hosts: vec!["www.example.org".into()] };
            assert_eq!(verifier.verify_server_cert(&cert, &[], &name, &[], now).unwrap_err(), Error::InvalidCertificate(error));
        }
    }
}
