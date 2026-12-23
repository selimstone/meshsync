use clap::{ArgAction, Args, Parser, Subcommand};
use meshsync_discovery::PeerDiscovery;
use meshsync_storage::SqliteStorage;
use meshsync_transport::{
    PeerId, QuicEndpoint, TlsIdentity, TransportConfig, receive_store, send_store,
};
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::{Duration, Instant};
use tokio::time::sleep;

#[derive(Debug, Parser)]
#[command(
    name = "meshsync-node",
    version,
    about = "MeshSync LAN peer discovery and authenticated node runtime"
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Args)]
struct DaemonArgs {
    #[arg(long)]
    peer_id: String,
    #[arg(long)]
    advertise_ip: String,
    #[arg(long, default_value = "0.0.0.0:46321")]
    bind: String,
    #[arg(long)]
    database: PathBuf,
    /// DER-encoded leaf certificate, PKCS#8 private key, and DER CA certificate.
    #[arg(long)]
    certificate: PathBuf,
    #[arg(long)]
    private_key: PathBuf,
    #[arg(long)]
    trusted_ca: PathBuf,
    /// Repeat for every remote peer ID permitted to transfer operations.
    #[arg(long = "allow-peer", required = true, action = ArgAction::Append)]
    allowed_peers: Vec<String>,
    #[arg(long = "allow-peer-fingerprint", required = true, action = ArgAction::Append, value_name = "PEER_ID=SHA256")]
    allowed_peer_fingerprints: Vec<String>,
}

#[derive(Debug, Args)]
struct SyncArgs {
    #[arg(long)]
    peer_id: String,
    #[arg(long)]
    expected_peer_id: String,
    /// SHA-256 fingerprint of the expected server leaf certificate (hex, optionally colon-separated).
    #[arg(long, value_name = "SHA256")]
    expected_peer_fingerprint: String,
    #[arg(long)]
    address: SocketAddr,
    /// Must match a DNS SAN in the remote peer's TLS certificate.
    #[arg(long)]
    server_name: String,
    #[arg(long)]
    database: PathBuf,
    #[arg(long)]
    certificate: PathBuf,
    #[arg(long)]
    private_key: PathBuf,
    #[arg(long)]
    trusted_ca: PathBuf,
    #[arg(long, default_value_t = 3)]
    retries: u32,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Discover MeshSync peers advertised on the local network using mDNS.
    Discover {
        #[arg(long, default_value_t = 8)]
        timeout_seconds: u64,
    },
    /// Advertise this node on the LAN and accept authenticated QUIC transfers.
    Daemon(DaemonArgs),
    /// Connect to a discovered peer and send this node's SQLite operation log.
    Sync(SyncArgs),
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    match Cli::parse().command {
        Commands::Discover { timeout_seconds } => discover(timeout_seconds),
        Commands::Daemon(args) => run_daemon(args).await,
        Commands::Sync(args) => run_sync(args).await,
    }
}

fn discover(timeout_seconds: u64) -> Result<(), Box<dyn Error>> {
    if timeout_seconds == 0 || timeout_seconds > 300 {
        return Err("timeout-seconds must be between 1 and 300".into());
    }
    let discovery = PeerDiscovery::browse()?;
    let deadline = Instant::now() + Duration::from_secs(timeout_seconds);
    let mut seen = HashSet::new();
    println!("Searching for MeshSync peers for {timeout_seconds}s...");
    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now());
        if let Some(peer) = discovery.next_peer(remaining.min(Duration::from_millis(750)))
            && seen.insert(peer.peer_id.clone())
        {
            println!(
                "peer={} address={} port={} host={} protocol={}",
                peer.peer_id,
                peer.addresses
                    .iter()
                    .map(|address| address.to_string())
                    .collect::<Vec<_>>()
                    .join(","),
                peer.port,
                peer.host_name,
                peer.protocol_version
            );
            println!(
                "  Discovery data is untrusted until QUIC TLS and the peer allow-list succeed."
            );
        }
    }
    discovery.shutdown();
    println!("Discovery finished. {} unique peer(s) found.", seen.len());
    Ok(())
}

async fn run_daemon(args: DaemonArgs) -> Result<(), Box<dyn Error>> {
    let DaemonArgs {
        peer_id,
        advertise_ip,
        bind,
        database,
        certificate,
        private_key,
        trusted_ca,
        allowed_peers,
        allowed_peer_fingerprints,
    } = args;
    let local_peer = PeerId::new(peer_id.clone())?;
    let allowed_ids: HashSet<String> = allowed_peers.into_iter().collect();
    if allowed_ids.is_empty() {
        return Err("at least one --allow-peer is required".into());
    }
    if allowed_ids.contains(&peer_id) {
        return Err("the local peer ID must not appear in --allow-peer".into());
    }
    for id in &allowed_ids {
        PeerId::new(id.clone())?;
    }
    let allowed = parse_peer_fingerprints(&allowed_peer_fingerprints)?;
    if allowed.len() != allowed_ids.len() || allowed.keys().any(|peer| !allowed_ids.contains(peer))
    {
        return Err(
            "provide exactly one --allow-peer-fingerprint PEER_ID=SHA256 for every --allow-peer"
                .into(),
        );
    }

    let identity = load_identity(&certificate, &private_key, &trusted_ca)?;
    let bind_address: SocketAddr = bind.parse()?;
    let endpoint = QuicEndpoint::server(bind_address, &identity, TransportConfig::default())?;
    let actual_address = endpoint.local_address()?;
    let instance = format!(
        "mesh-{}",
        peer_id
            .chars()
            .filter(|character| character.is_ascii_alphanumeric())
            .take(9)
            .collect::<String>()
    );
    let host = format!("{}.local.", instance.to_ascii_lowercase());
    let discovery = PeerDiscovery::publish_and_browse(
        &peer_id,
        &instance,
        &host,
        &advertise_ip,
        actual_address.port(),
    )?;

    let running = Arc::new(AtomicBool::new(true));
    let discovery_running = Arc::clone(&running);
    let discovery_thread = std::thread::spawn(move || {
        while discovery_running.load(Ordering::Relaxed) {
            if let Some(peer) = discovery.next_peer(Duration::from_millis(500)) {
                println!(
                    "[discovery] peer={} addresses={:?} port={}",
                    peer.peer_id, peer.addresses, peer.port
                );
            }
        }
        discovery.shutdown();
    });

    let mut storage = SqliteStorage::open(&database)?;
    println!(
        "MeshSync node '{}' listening on {}",
        peer_id, actual_address
    );
    println!(
        "Advertising {} on mDNS service _meshsync._udp.local.",
        advertise_ip
    );
    println!(
        "Allowed peer IDs: {}",
        allowed.keys().cloned().collect::<Vec<_>>().join(", ")
    );
    println!("Press Ctrl+C to stop.");

    loop {
        tokio::select! {
            signal = tokio::signal::ctrl_c() => {
                signal?;
                println!("Shutdown requested.");
                break;
            }
            accepted = endpoint.accept() => {
                match accepted {
                    Ok(connection) => {
                        if let Err(error) = handle_incoming(
                            &connection,
                            &local_peer,
                            &allowed,
                            &mut storage,
                        ).await {
                            eprintln!("[peer] connection rejected or transfer failed: {error}");
                        }
                    }
                    Err(error) => eprintln!("[transport] accept failed: {error}"),
                }
            }
        }
    }

    running.store(false, Ordering::Relaxed);
    let _ = discovery_thread.join();
    endpoint.close();
    Ok(())
}

async fn handle_incoming(
    connection: &meshsync_transport::QuicConnection,
    local_peer: &PeerId,
    allowed_peers: &HashMap<String, String>,
    storage: &mut SqliteStorage,
) -> Result<(), Box<dyn Error>> {
    let remote = connection.receive_handshake().await?;
    let Some(expected_fingerprint) = allowed_peers.get(remote.peer_id.as_str()) else {
        connection.close("peer ID is not allow-listed");
        return Err(format!("peer '{}' is not allow-listed", remote.peer_id).into());
    };
    let actual_fingerprint = connection.peer_certificate_sha256()?;
    if actual_fingerprint != *expected_fingerprint {
        connection.close("peer certificate fingerprint mismatch");
        return Err(format!(
            "TLS certificate fingerprint does not match peer '{}'",
            remote.peer_id
        )
        .into());
    }
    connection.send_handshake(local_peer.clone()).await?;
    let report = receive_store(connection, storage).await?;
    println!(
        "[sync] peer={} processed={} stored={} duplicates={}",
        remote.peer_id,
        report.operations_processed,
        report.operations_stored,
        report.duplicates_skipped
    );
    Ok(())
}

async fn run_sync(args: SyncArgs) -> Result<(), Box<dyn Error>> {
    let local_peer = PeerId::new(args.peer_id.clone())?;
    PeerId::new(args.expected_peer_id.clone())?;
    if args.retries > 20 {
        return Err("retries must be 0..=20".into());
    }

    let mut delay = Duration::from_millis(500);
    for attempt in 0..=args.retries {
        match sync_once(&local_peer, &args).await {
            Ok(()) => return Ok(()),
            Err(error) if attempt < args.retries => {
                eprintln!(
                    "[sync] attempt {}/{} failed: {}. Retrying in {:?}.",
                    attempt + 1,
                    args.retries + 1,
                    error,
                    delay
                );
                sleep(delay).await;
                delay = (delay * 2).min(Duration::from_secs(30));
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}

async fn sync_once(local_peer: &PeerId, args: &SyncArgs) -> Result<(), Box<dyn Error>> {
    let identity = load_identity(&args.certificate, &args.private_key, &args.trusted_ca)?;
    let bind_address: SocketAddr = "0.0.0.0:0".parse()?;
    let endpoint = QuicEndpoint::client(bind_address, &identity, TransportConfig::default())?;
    let connection = endpoint.connect(args.address, &args.server_name).await?;
    let expected_fingerprint = normalize_fingerprint(&args.expected_peer_fingerprint)?;
    let actual_fingerprint = connection.peer_certificate_sha256()?;
    if actual_fingerprint != expected_fingerprint {
        connection.close("server certificate fingerprint mismatch");
        return Err(
            "server TLS certificate fingerprint does not match --expected-peer-fingerprint".into(),
        );
    }
    connection.send_handshake(local_peer.clone()).await?;
    let remote = connection.receive_handshake().await?;
    if remote.peer_id.as_str() != args.expected_peer_id.as_str() {
        connection.close("unexpected peer ID");
        return Err(format!(
            "expected peer '{}', received '{}'",
            args.expected_peer_id, remote.peer_id
        )
        .into());
    }

    let storage = SqliteStorage::open(&args.database)?;
    let report = send_store(&connection, &storage).await?;
    println!(
        "[sync] peer={} processed={} stored={} duplicates={}",
        remote.peer_id,
        report.operations_processed,
        report.operations_stored,
        report.duplicates_skipped
    );
    endpoint.close();
    Ok(())
}

fn normalize_fingerprint(value: &str) -> Result<String, Box<dyn Error>> {
    let normalized = value.trim().replace(':', "").to_ascii_lowercase();
    if normalized.len() != 64 || !normalized.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(
            "certificate fingerprint must contain exactly 64 hexadecimal characters".into(),
        );
    }
    Ok(normalized)
}

fn parse_peer_fingerprints(values: &[String]) -> Result<HashMap<String, String>, Box<dyn Error>> {
    let mut fingerprints = HashMap::new();
    let mut unique_fingerprints = HashSet::new();
    for value in values {
        let (peer_id, fingerprint) = value
            .split_once('=')
            .ok_or("fingerprint entries must use PEER_ID=SHA256 format")?;
        let peer_id = peer_id.trim();
        PeerId::new(peer_id.to_owned())?;
        let fingerprint = normalize_fingerprint(fingerprint)?;
        if !unique_fingerprints.insert(fingerprint.clone()) {
            return Err(
                "the same TLS certificate fingerprint cannot be assigned to multiple peer IDs"
                    .into(),
            );
        }
        if fingerprints
            .insert(peer_id.to_owned(), fingerprint)
            .is_some()
        {
            return Err(
                format!("duplicate certificate fingerprint mapping for peer '{peer_id}'").into(),
            );
        }
    }
    Ok(fingerprints)
}
fn load_identity(
    certificate: &Path,
    private_key: &Path,
    trusted_ca: &Path,
) -> Result<TlsIdentity, Box<dyn Error>> {
    let certificate = std::fs::read(certificate)?;
    let private_key = std::fs::read(private_key)?;
    let trusted_ca = std::fs::read(trusted_ca)?;
    Ok(TlsIdentity::from_der(
        vec![certificate],
        private_key,
        vec![trusted_ca],
    )?)
}

#[cfg(test)]
mod fingerprint_tests {
    use super::*;

    #[test]
    fn normalizes_sha256_fingerprint() {
        let input = "AA".repeat(32);
        assert_eq!(normalize_fingerprint(&input).unwrap(), "aa".repeat(32));
    }

    #[test]
    fn parses_peer_fingerprint_mapping() {
        let value = format!("peer-a={}", "ab".repeat(32));
        let parsed = parse_peer_fingerprints(&[value]).unwrap();
        assert_eq!(parsed.get("peer-a").unwrap(), &"ab".repeat(32));
    }

    #[test]
    fn rejects_malformed_fingerprint() {
        assert!(normalize_fingerprint("not-a-fingerprint").is_err());
    }

    #[test]
    fn rejects_duplicate_certificate_fingerprints() {
        let fingerprint = "cd".repeat(32);
        let values = vec![
            format!("peer-a={fingerprint}"),
            format!("peer-b={fingerprint}"),
        ];
        assert!(parse_peer_fingerprints(&values).is_err());
    }
}
