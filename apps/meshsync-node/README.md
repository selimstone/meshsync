# meshsync-node

MeshSync node runtime and command-line application.

The executable supports peer discovery, daemon operation, and one-way operation-log transfer to a daemon peer. It does not automatically select a discovered peer or provide bidirectional synchronization in a single command.

## Build

Building requires Rust 1.89 or newer, CMake, and a C compiler for native dependencies. On Windows, install Visual Studio C++ Build Tools with the MSVC linker and Windows SDK.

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

See [the full user guide](../../docs/USER_GUIDE.md) for certificate setup, two-node examples, network checks, Windows 7 compatibility notes, and troubleshooting.
