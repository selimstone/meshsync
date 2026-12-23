use mdns_sd::{Receiver, ServiceDaemon, ServiceEvent, ServiceInfo};
use std::net::Ipv4Addr;
use std::time::Duration;
use thiserror::Error;

pub const SERVICE_TYPE: &str = "_meshsync._udp.local.";
pub const DISCOVERY_PROTOCOL_VERSION: &str = "1";

#[derive(Debug, Error)]
pub enum DiscoveryError {
    #[error("mDNS error: {0}")]
    Mdns(String),
    #[error("invalid peer identifier")]
    InvalidPeerId,
    #[error("invalid mDNS instance name; use 1-15 ASCII letters, digits, or hyphens")]
    InvalidInstanceName,
    #[error("invalid advertised IP address: {0}")]
    InvalidAddress(String),
}

pub type Result<T> = std::result::Result<T, DiscoveryError>;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PeerRecord {
    pub peer_id: String,
    pub instance_name: String,
    pub host_name: String,
    pub addresses: Vec<Ipv4Addr>,
    pub port: u16,
    pub protocol_version: String,
}

impl PeerRecord {
    fn from_resolved(service: &mdns_sd::ResolvedService) -> Option<Self> {
        let peer_id = service.get_property_val_str("peer_id")?.to_owned();
        if !valid_peer_id(&peer_id) {
            return None;
        }
        let protocol_version = service.get_property_val_str("protocol")?.to_owned();
        if protocol_version != DISCOVERY_PROTOCOL_VERSION {
            return None;
        }
        if service.get_property_val_str("transport")? != "quic" {
            return None;
        }
        let mut addresses: Vec<Ipv4Addr> = service.get_addresses_v4().into_iter().collect();
        addresses.sort_unstable();
        if addresses.is_empty() || service.get_port() == 0 {
            return None;
        }
        let instance_name = service
            .fullname
            .split('.')
            .next()
            .unwrap_or_default()
            .to_owned();
        Some(Self {
            peer_id,
            instance_name,
            host_name: service.get_hostname().to_owned(),
            addresses,
            port: service.get_port(),
            protocol_version,
        })
    }
}

pub struct PeerDiscovery {
    daemon: ServiceDaemon,
    receiver: Receiver<ServiceEvent>,
}

impl PeerDiscovery {
    pub fn browse() -> Result<Self> {
        let daemon =
            ServiceDaemon::new().map_err(|error| DiscoveryError::Mdns(error.to_string()))?;
        let receiver = daemon
            .browse(SERVICE_TYPE)
            .map_err(|error| DiscoveryError::Mdns(error.to_string()))?;
        Ok(Self { daemon, receiver })
    }

    pub fn publish_and_browse(
        peer_id: &str,
        instance_name: &str,
        host_name: &str,
        advertised_ip: &str,
        port: u16,
    ) -> Result<Self> {
        if !valid_peer_id(peer_id) {
            return Err(DiscoveryError::InvalidPeerId);
        }
        if instance_name.is_empty()
            || instance_name.len() > 15
            || !instance_name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        {
            return Err(DiscoveryError::InvalidInstanceName);
        }
        advertised_ip
            .parse::<Ipv4Addr>()
            .map_err(|_| DiscoveryError::InvalidAddress(advertised_ip.to_owned()))?;
        if port == 0 {
            return Err(DiscoveryError::InvalidAddress("port 0".to_owned()));
        }

        let daemon =
            ServiceDaemon::new().map_err(|error| DiscoveryError::Mdns(error.to_string()))?;
        let receiver = daemon
            .browse(SERVICE_TYPE)
            .map_err(|error| DiscoveryError::Mdns(error.to_string()))?;
        let properties = [
            ("peer_id", peer_id),
            ("protocol", DISCOVERY_PROTOCOL_VERSION),
            ("transport", "quic"),
        ];
        let service = ServiceInfo::new(
            SERVICE_TYPE,
            instance_name,
            host_name,
            advertised_ip,
            port,
            &properties[..],
        )
        .map_err(|error| DiscoveryError::Mdns(error.to_string()))?;
        daemon
            .register(service)
            .map_err(|error| DiscoveryError::Mdns(error.to_string()))?;
        Ok(Self { daemon, receiver })
    }

    /// Waits for one resolved MeshSync peer. Unresolved, malformed, and
    /// incompatible advertisements are ignored.
    pub fn next_peer(&self, timeout: Duration) -> Option<PeerRecord> {
        let started = std::time::Instant::now();
        loop {
            let remaining = timeout.checked_sub(started.elapsed())?;
            match self.receiver.recv_timeout(remaining) {
                Ok(ServiceEvent::ServiceResolved(service)) => {
                    if let Some(peer) = PeerRecord::from_resolved(&service) {
                        return Some(peer);
                    }
                }
                Ok(_) => {}
                Err(_) => return None,
            }
        }
    }

    pub fn shutdown(&self) {
        if let Err(error) = self.daemon.shutdown() {
            eprintln!("mDNS shutdown reported an error: {error}");
        }
    }
}

fn valid_peer_id(value: &str) -> bool {
    !value.is_empty()
        && value.len() <= 128
        && value
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || b"-_.".contains(&byte))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn service_type_is_a_valid_meshsync_udp_service() {
        assert_eq!(SERVICE_TYPE, "_meshsync._udp.local.");
    }

    #[test]
    fn peer_identifier_validation_rejects_empty_and_control_characters() {
        assert!(!valid_peer_id(""));
        assert!(!valid_peer_id("peer one"));
        assert!(!valid_peer_id("peer\n"));
        assert!(valid_peer_id("peer-01.node"));
    }
}
