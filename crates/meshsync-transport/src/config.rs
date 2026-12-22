#[derive(Debug, Clone)]
pub struct TransportConfig {
    /// Maximum serialized size of a single protocol message.
    pub max_message_size: usize,
    /// Upper bound for establishing a QUIC connection.
    pub connect_timeout: std::time::Duration,
    /// Upper bound for waiting for an incoming connection.
    pub accept_timeout: std::time::Duration,
    /// Upper bound for opening or receiving a single protocol message.
    pub stream_timeout: std::time::Duration,
}

impl Default for TransportConfig {
    fn default() -> Self {
        Self {
            max_message_size: 8 * 1024 * 1024,
            connect_timeout: std::time::Duration::from_secs(10),
            accept_timeout: std::time::Duration::from_secs(30),
            stream_timeout: std::time::Duration::from_secs(15),
        }
    }
}

impl TransportConfig {
    pub fn validate(&self) -> bool {
        self.max_message_size > 0
            && !self.connect_timeout.is_zero()
            && !self.accept_timeout.is_zero()
            && !self.stream_timeout.is_zero()
    }
}
