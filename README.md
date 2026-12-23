# MeshSync

MeshSync is an early-stage Rust project exploring offline-first, peer-to-peer data replication over local networks.

Version **0.2.0** introduces the node runtime, LAN peer discovery, authenticated QUIC transport, SQLite-backed operation storage, and operation-log synchronization.

> **Status:** Experimental. MeshSync is not production-ready. Physical cross-device QUIC synchronization and security hardening are still in progress.

## Features

- Device and operation identities.
- Vector clocks and causal metadata.
- Operation logs and replica state.
- SQLite-backed persistent storage.
- LAN peer discovery using mDNS/DNS-SD.
- Authenticated QUIC transport with TLS certificate validation.
- Explicit peer-ID verification and server-side peer allow-lists.
- Node commands for discovery, daemon operation, and synchronization.
- Bounded retry with exponential backoff.
- Duplicate operation-ID handling for idempotent synchronization.

## Published Rust crates

| Crate | Description |
|---|---|
| [meshsync-core](https://crates.io/crates/meshsync-core) | Core identity, operations, vector clocks, operation logs, and replica state. |
| [meshsync-storage](https://crates.io/crates/meshsync-storage) | SQLite-backed persistence and operation-log storage. |
| [meshsync-sync](https://crates.io/crates/meshsync-sync) | In-process anti-entropy and operation synchronization primitives. |

Install the published libraries with:

```bash
cargo add meshsync-core
cargo add meshsync-storage
cargo add meshsync-sync
```

## Workspace

| Component | Responsibility |
|---|---|
| `meshsync-core` | Identity, operations, vector clocks, replica state |
| `meshsync-crdt` | Experimental CRDT implementation |
| `meshsync-storage` | SQLite persistence |
| `meshsync-sync` | Anti-entropy and operation synchronization |
| `meshsync-discovery` | mDNS/DNS-SD peer discovery |
| `meshsync-transport` | Authenticated QUIC transport |
| `meshsync-node` | Node runtime and CLI commands |
| `meshsync-cli` | Additional CLI workspace application |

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
- `sync` — connect to an expected peer and transfer operation logs.

See the [node runtime guide](apps/meshsync-node/README.md) for command examples, certificate requirements, and configuration details.

## Security

- TLS certificate validation remains enabled.
- The connecting peer can require an expected remote peer ID.
- The receiving node enforces an explicit peer allow-list.
- Discovery metadata is not treated as authentication.
- Never commit private keys, production certificates, or database files to the repository.

Use individual node certificates and a trusted CA. The current node runtime consumes DER certificate and PKCS#8 DER private-key files.

## Validation status

The v0.2.0 workspace passed local formatting, workspace tests, and Clippy checks.

Physical LAN testing confirmed UDP communication between a Windows 7 computer and a Windows 11 computer.

**End-to-end MeshSync QUIC synchronization between those physical computers remains unverified.** The final Windows 7-targeted executable also requires further runtime compatibility validation.

## Known limitations

Before production use, MeshSync still needs:

- Successful end-to-end synchronization testing across physical devices.
- Certificate provisioning and peer-identity binding validation.
- Atomic multi-operation persistence and crash-recovery testing.
- Resource quotas, rate limits, and adversarial transport testing.
- Reconnect and peer-expiry tests under real network interruptions.
- Further security, dependency, and license audits.

See the [v0.2.0 acceptance checklist](docs/V0.2.0_ACCEPTANCE.md), [architecture](docs/ARCHITECTURE.md), and [release scope](docs/RELEASE_SCOPE.md).

## Release

[MeshSync v0.2.0 on GitHub](https://github.com/selimstone/meshsync/releases/tag/v0.2.0)

## License

Apache-2.0. See [LICENSE](LICENSE).
