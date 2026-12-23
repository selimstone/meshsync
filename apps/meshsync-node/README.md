# meshsync-node

MeshSync node runtime and command-line application.

The executable supports peer discovery, daemon operation, and synchronization with another node.

## Build

```powershell
cargo build --release -p meshsync-node
```

## Commands

```powershell
.\target\release\meshsync-node.exe --help
.\target\release\meshsync-node.exe discover --help
.\target\release\meshsync-node.exe daemon --help
.\target\release\meshsync-node.exe sync --help
```

## Certificates

The runtime uses DER certificate files, a PKCS#8 DER private key, and a trusted CA certificate.

Protect private keys and never commit them.

The server certificate must be valid for the server name used by the connecting client. Configure the peer allow-list and certificate fingerprint pinning on the accepting node. Configure the expected peer identity and server fingerprint on the initiating node.

Generate the SHA-256 fingerprint from the DER leaf certificate:

```powershell
Get-FileHash .\certs\node-cert.der -Algorithm SHA256
```

## Network

The daemon advertises a reachable LAN address and accepts QUIC traffic over UDP. Permit the configured UDP port in the host firewall.

mDNS discovery is intended for the local network. Discovery results are not authenticated identities; authentication happens through the configured TLS and peer-verification process.

## Operational limits

- No automatic NAT traversal.
- No automatic relay across isolated networks.
- No Windows Service integration is claimed.
- No distributed transaction guarantee is claimed.
- Keep backups of SQLite databases during testing.

See [the full user guide](../../docs/USER_GUIDE.md) for setup, network checks, and troubleshooting.
