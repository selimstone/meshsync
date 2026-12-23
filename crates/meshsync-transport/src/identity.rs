use crate::error::{Result, TransportError};
use quinn::{ClientConfig, ServerConfig};
use rustls::RootCertStore;
use rustls::pki_types::{CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer};
use rustls::server::WebPkiClientVerifier;
use std::sync::Arc;

/// Local TLS identity and the CA certificates trusted for both peer roles.
///
/// Certificate and private-key inputs are DER encoded. The private key must be
/// PKCS#8. Each peer should receive its own leaf certificate and private key,
/// signed by a CA trusted by the other peers.
#[derive(Clone)]
pub struct TlsIdentity {
    certificate_chain: Vec<Vec<u8>>,
    private_key_pkcs8: Vec<u8>,
    trusted_ca_certificates: Vec<Vec<u8>>,
}

impl TlsIdentity {
    pub fn from_der(
        certificate_chain: Vec<Vec<u8>>,
        private_key_pkcs8: Vec<u8>,
        trusted_ca_certificates: Vec<Vec<u8>>,
    ) -> Result<Self> {
        if certificate_chain.is_empty()
            || certificate_chain.iter().any(Vec::is_empty)
            || private_key_pkcs8.is_empty()
            || trusted_ca_certificates.is_empty()
            || trusted_ca_certificates.iter().any(Vec::is_empty)
        {
            return Err(TransportError::TlsVerifier(
                "certificate chain, PKCS#8 private key, and trusted CA certificates are required"
                    .to_owned(),
            ));
        }

        Ok(Self {
            certificate_chain,
            private_key_pkcs8,
            trusted_ca_certificates,
        })
    }

    fn root_store(&self) -> Result<RootCertStore> {
        let mut roots = RootCertStore::empty();
        for certificate in &self.trusted_ca_certificates {
            roots.add(CertificateDer::from(certificate.clone()))?;
        }
        Ok(roots)
    }

    fn certificate_chain(&self) -> Vec<CertificateDer<'static>> {
        self.certificate_chain
            .iter()
            .cloned()
            .map(CertificateDer::from)
            .collect()
    }

    fn private_key(&self) -> PrivateKeyDer<'static> {
        PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(self.private_key_pkcs8.clone()))
    }

    pub(crate) fn server_config(&self) -> Result<ServerConfig> {
        let roots = Arc::new(self.root_store()?);
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let verifier = WebPkiClientVerifier::builder_with_provider(roots, provider.clone())
            .build()
            .map_err(|error| TransportError::TlsVerifier(error.to_string()))?;

        let mut tls = rustls::ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .with_client_cert_verifier(verifier)
            .with_single_cert(self.certificate_chain(), self.private_key())?;
        tls.alpn_protocols = vec![b"meshsync/1".to_vec()];

        let quic_tls = quinn::crypto::rustls::QuicServerConfig::try_from(tls)
            .map_err(|error| TransportError::QuicTls(error.to_string()))?;
        Ok(ServerConfig::with_crypto(Arc::new(quic_tls)))
    }

    pub(crate) fn client_config(&self) -> Result<ClientConfig> {
        let roots = self.root_store()?;
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let mut tls = rustls::ClientConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])?
            .with_root_certificates(roots)
            .with_client_auth_cert(self.certificate_chain(), self.private_key())?;
        tls.alpn_protocols = vec![b"meshsync/1".to_vec()];

        let quic_tls = quinn::crypto::rustls::QuicClientConfig::try_from(tls)
            .map_err(|error| TransportError::QuicTls(error.to_string()))?;
        Ok(ClientConfig::new(Arc::new(quic_tls)))
    }
}
