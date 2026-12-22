use crate::codec;
use crate::error::{Result, TransportError};
use crate::peer::PeerId;
use crate::protocol::{PROTOCOL_VERSION, PeerHandshake, WireMessage};
use quinn::Connection;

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
            codec::decode(&bytes)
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
                Ok(handshake)
            }
            other => Err(TransportError::UnexpectedMessage(format!(
                "expected handshake, received {other:?}"
            ))),
        }
    }

    pub fn close(&self, reason: &str) {
        self.inner
            .close(quinn::VarInt::from_u32(0), reason.as_bytes());
    }
}
