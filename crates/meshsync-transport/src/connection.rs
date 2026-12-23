use crate::codec;
use crate::error::{Result, TransportError};
use crate::peer::PeerId;
use crate::protocol::{PROTOCOL_VERSION, PeerHandshake, WireMessage};
use quinn::Connection;
use rustls::pki_types::CertificateDer;
use sha2::{Digest, Sha256};

pub struct QuicConnection {
    inner: Connection,
    max_message_size: usize,
    stream_timeout: std::time::Duration,
}

impl QuicConnection {
    pub(crate) fn new(
        inner: Connection,
        max_message_size: usize,
        stream_timeout: std::time::Duration,
    ) -> Self {
        Self {
            inner,
            max_message_size,
            stream_timeout,
        }
    }

    pub fn remote_address(&self) -> std::net::SocketAddr {
        self.inner.remote_address()
    }

    pub async fn send_message(&self, message: &WireMessage) -> Result<()> {
        let bytes = codec::encode(message)?;
        if bytes.len() > self.max_message_size {
            return Err(TransportError::MessageTooLarge {
                actual: bytes.len(),
                maximum: self.max_message_size,
            });
        }

        tokio::time::timeout(self.stream_timeout, async {
            let mut stream = self.inner.open_uni().await?;
            stream
                .write_all(&bytes)
                .await
                .map_err(|error| TransportError::StreamWrite(error.to_string()))?;
            stream
                .finish()
                .map_err(|error| TransportError::UnexpectedMessage(error.to_string()))?;
            Ok::<(), TransportError>(())
        })
        .await
        .map_err(|_| TransportError::Timeout("send message"))??;
        Ok(())
    }

    pub async fn receive_message(&self) -> Result<WireMessage> {
        self.receive_message_with_size()
            .await
            .map(|(message, _)| message)
    }

    pub(crate) async fn receive_message_with_size(&self) -> Result<(WireMessage, usize)> {
        tokio::time::timeout(self.stream_timeout, async {
            let mut stream = self.inner.accept_uni().await?;
            let bytes = stream
                .read_to_end(self.max_message_size)
                .await
                .map_err(|error| TransportError::Codec(error.to_string()))?;
            if bytes.len() > self.max_message_size {
                return Err(TransportError::MessageTooLarge {
                    actual: bytes.len(),
                    maximum: self.max_message_size,
                });
            }
            let size = bytes.len();
            let message = codec::decode(&bytes)?;
            Ok::<(WireMessage, usize), TransportError>((message, size))
        })
        .await
        .map_err(|_| TransportError::Timeout("receive message"))?
    }

    pub async fn send_handshake(&self, peer_id: PeerId) -> Result<()> {
        self.send_message(&WireMessage::Handshake(PeerHandshake::new(peer_id)))
            .await
    }

    pub async fn receive_handshake(&self) -> Result<PeerHandshake> {
        match self.receive_message().await? {
            WireMessage::Handshake(handshake) => {
                if handshake.protocol_version != PROTOCOL_VERSION {
                    return Err(TransportError::UnsupportedProtocolVersion(
                        handshake.protocol_version,
                    ));
                }
                PeerId::new(handshake.peer_id.as_str().to_owned()).map_err(|error| {
                    TransportError::UnexpectedMessage(format!(
                        "invalid peer ID in handshake: {error}"
                    ))
                })?;
                Ok(handshake)
            }
            other => Err(TransportError::UnexpectedMessage(format!(
                "expected handshake, received {other:?}"
            ))),
        }
    }

    /// Returns the SHA-256 fingerprint of the authenticated peer's leaf TLS certificate.
    /// The fingerprint is safe to publish; it is used as an out-of-band identity pin.
    pub fn peer_certificate_sha256(&self) -> Result<String> {
        let identity = self.inner.peer_identity().ok_or_else(|| {
            TransportError::TlsVerifier("peer certificate identity is unavailable".to_owned())
        })?;
        let certificates = identity
            .downcast_ref::<Vec<CertificateDer<'static>>>()
            .ok_or_else(|| {
                TransportError::TlsVerifier(
                    "unexpected TLS peer identity type; expected rustls certificate chain"
                        .to_owned(),
                )
            })?;
        let leaf = certificates.first().ok_or_else(|| {
            TransportError::TlsVerifier("peer certificate chain is empty".to_owned())
        })?;
        let digest = Sha256::digest(leaf.as_ref());
        Ok(digest.iter().map(|byte| format!("{byte:02x}")).collect())
    }
    /// Verifies the authenticated peer's leaf certificate against an out-of-band SHA-256 pin.
    /// The connection is closed immediately when the supplied pin is malformed or mismatched.
    pub fn verify_peer_certificate_sha256(&self, expected: &str) -> Result<()> {
        let expected = expected.trim().replace(':', "").to_ascii_lowercase();
        if expected.len() != 64 || !expected.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            self.close("invalid certificate fingerprint pin");
            return Err(TransportError::TlsVerifier(
                "expected certificate fingerprint must contain 64 hexadecimal characters"
                    .to_owned(),
            ));
        }

        let actual = self.peer_certificate_sha256()?;
        if actual != expected {
            self.close("peer certificate fingerprint mismatch");
            return Err(TransportError::TlsVerifier(
                "peer certificate fingerprint mismatch".to_owned(),
            ));
        }

        Ok(())
    }
    pub fn close(&self, reason: &str) {
        self.inner
            .close(quinn::VarInt::from_u32(0), reason.as_bytes());
    }
}
