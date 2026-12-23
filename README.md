# MeshSync

MeshSync is an experimental Rust-based, offline-first peer-to-peer data replication system designed for local networks.

The 0.2.x release line includes SQLite-backed operation persistence, LAN peer discovery, authenticated QUIC communication, and operation-log synchronization.

> **Status: Experimental.** MeshSync has undergone functional and security-focused testing, but it is not independently security-audited or production-certified.

## Features

- Device and operation identities.
- Vector clocks and causal metadata.
- Operation logs and replica state.
- SQLite-backed persistent operation storage.
- LAN peer discovery using mDNS/DNS-SD.
- Authenticated QUIC transport with TLS certificate validation.
- Explicit peer identity allow-lists.
- SHA-256 certificate fingerprint verification.
- Bounded operation-log pagination and transfer-size limits.
- Retry handling for interrupted synchronization.
- Duplicate operation handling during repeated synchronization.

## Published Rust crates

| Crate | Published version | Description |
|---|---:|---|
| `meshsync-core` | `0.2.1` | Identity, operations, vector clocks, and replica state |
| `meshsync-storage` | `0.2.2` | SQLite-backed persistence |
| `meshsync-sync` | `0.2.1` | Operation synchronization primitives |

Install the published libraries:

```bash
cargo add meshsync-core
cargo add meshsync-storage
cargo add meshsync-sync
```

## Workspace

| Component | Responsibility |
|---|---|
| `meshsync-core` | Identity, operations, vector clocks, replica state |
| `meshsync-crdt` | Experimental CRDT workspace component |
| `meshsync-storage` | SQLite persistence |
| `meshsync-sync` | Operation synchronization |
| `meshsync-discovery` | mDNS/DNS-SD peer discovery |
| `meshsync-transport` | Authenticated QUIC transport |
| `meshsync-node` | Node runtime and CLI |

## Build from source

Requires a Rust toolchain.

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p meshsync-node
```

## Node usage

The node runtime provides three commands:

- `discover` — find MeshSync peers on the local network.
- `daemon` — advertise a node and accept authenticated QUIC transfers.
- `sync` — connect to an expected peer and synchronize operation logs.

Build the node and inspect its available commands:

```powershell
cargo build --release -p meshsync-node
.\target\release\meshsync-node.exe --help
.\target\release\meshsync-node.exe discover --help
.\target\release\meshsync-node.exe daemon --help
.\target\release\meshsync-node.exe sync --help
```

See [the node runtime guide](docs/USER_GUIDE.md) for setup and configuration details.

## Security

MeshSync includes:

- TLS-authenticated QUIC communication.
- Certificate-chain and server-name validation.
- Explicit peer identity allow-lists.
- SHA-256 certificate fingerprint pinning.
- Bounded operation-log transfers.
- Duplicate-operation handling.

Discovery metadata is not authentication. Operators must protect private keys, verify peer identities, configure trusted certificates, and restrict network access to trusted peers.

Never commit private keys, production certificates, database files, or secrets.

See [SECURITY.md](SECURITY.md).

## Validation

The 0.2.x release line has undergone:

- Physical-device QUIC connection testing.
- Windows 7 and Windows 11 compatibility checks.
- SQLite operation transfer testing.
- Repeated synchronization and duplicate-operation verification.
- Security-focused review.
- Workspace formatting, tests, and Clippy validation.
- CI validation across supported build environments.

These tests do not constitute an independent security audit or production certification.

## Known limitations

- No Internet-wide peer discovery or automatic NAT traversal.
- No distributed consensus or atomic multi-node transactions.
- The CRDT workspace component remains experimental.
- No guarantee of production suitability for sensitive or mission-critical workloads.
- The dependency audit has reported an unmaintained `bincode` 1.3.x dependency warning.

## Documentation

- [User Guide](docs/USER_GUIDE.md)
- [Architecture](docs/ARCHITECTURE.md)
- [Release Scope](docs/RELEASE_SCOPE.md)
- [v0.2.0 Acceptance Record](docs/V0.2.0_ACCEPTANCE.md)
- [Changelog](CHANGELOG.md)
- [Security Policy](SECURITY.md)

## License

Apache-2.0. See [LICENSE](LICENSE).
