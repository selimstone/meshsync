use thiserror::Error;

#[derive(Debug, Error)]
pub enum TransportError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),

    #[error("QUIC connection error: {0}")]
    Connection(#[from] quinn::ConnectionError),

    #[error("QUIC connect error: {0}")]
    Connect(#[from] quinn::ConnectError),

    #[error("QUIC stream write error: {0}")]
    StreamWrite(String),

    #[error("TLS configuration error: {0}")]
    Tls(#[from] rustls::Error),

    #[error("QUIC TLS configuration error: {0}")]
    QuicTls(String),

    #[error("TLS verifier configuration error: {0}")]
    TlsVerifier(String),

    #[error("message codec error: {0}")]
    Codec(String),

    #[error("message is too large: {actual} bytes (maximum {maximum} bytes)")]
    MessageTooLarge { actual: usize, maximum: usize },

    #[error("QUIC endpoint is closed")]
    EndpointClosed,

    #[error("operation timed out: {0}")]
    Timeout(&'static str),

    #[error("invalid peer identifier")]
    InvalidPeerId,

    #[error("unsupported protocol version: {0}")]
    UnsupportedProtocolVersion(u16),

    #[error("unexpected protocol message: {0}")]
    UnexpectedMessage(String),

    #[error("storage error: {0}")]
    Storage(#[from] meshsync_storage::StorageError),

    #[error("remote peer rejected transfer: {0}")]
    RemoteRejected(String),

    #[error("transfer contains too many operations: {actual} (maximum {maximum})")]
    TransferLimitExceeded { actual: u64, maximum: u64 },
}

pub type Result<T> = std::result::Result<T, TransportError>;
