use crate::config::TransportConfig;
use crate::connection::QuicConnection;
use crate::error::{Result, TransportError};
use crate::identity::TlsIdentity;
use quinn::Endpoint;
use std::net::SocketAddr;

pub struct QuicEndpoint {
    endpoint: Endpoint,
    config: TransportConfig,
}

impl QuicEndpoint {
    pub fn server(
        bind_address: SocketAddr,
        identity: &TlsIdentity,
        config: TransportConfig,
    ) -> Result<Self> {
        if !config.validate() {
            return Err(TransportError::Codec(
                "max_message_size must be greater than zero".to_owned(),
            ));
        }

        let server_config = identity.server_config()?;
        let endpoint = Endpoint::server(server_config, bind_address)?;
        Ok(Self { endpoint, config })
    }

    pub fn client(
        bind_address: SocketAddr,
        identity: &TlsIdentity,
        config: TransportConfig,
    ) -> Result<Self> {
        if !config.validate() {
            return Err(TransportError::Codec(
                "max_message_size must be greater than zero".to_owned(),
            ));
        }

        let mut endpoint = Endpoint::client(bind_address)?;
        endpoint.set_default_client_config(identity.client_config()?);
        Ok(Self { endpoint, config })
    }

    pub fn local_address(&self) -> Result<SocketAddr> {
        Ok(self.endpoint.local_addr()?)
    }

    pub async fn connect(
        &self,
        remote_address: SocketAddr,
        server_name: &str,
    ) -> Result<QuicConnection> {
        let connecting = self.endpoint.connect(remote_address, server_name)?;
        let connection = tokio::time::timeout(self.config.connect_timeout, connecting)
            .await
            .map_err(|_| TransportError::Timeout("connect"))??;
        Ok(QuicConnection::new(
            connection,
            self.config.max_message_size,
            self.config.stream_timeout,
        ))
    }

    pub async fn accept(&self) -> Result<QuicConnection> {
        let incoming = tokio::time::timeout(self.config.accept_timeout, self.endpoint.accept())
            .await
            .map_err(|_| TransportError::Timeout("accept incoming connection"))?
            .ok_or(TransportError::EndpointClosed)?;
        let connection = tokio::time::timeout(self.config.connect_timeout, incoming)
            .await
            .map_err(|_| TransportError::Timeout("complete incoming handshake"))??;
        Ok(QuicConnection::new(
            connection,
            self.config.max_message_size,
            self.config.stream_timeout,
        ))
    }

    pub fn close(&self) {
        self.endpoint
            .close(quinn::VarInt::from_u32(0), b"endpoint shutdown");
    }
}
