# MeshSync

**Read this in: [English](README.md) · [Türkçe](README.tr.md) · [Deutsch](README.de.md)**

MeshSync is an experimental Rust-based, offline-first peer-to-peer data replication system designed for local networks.

The 0.2.x release line includes SQLite-backed operation persistence, LAN peer discovery, authenticated QUIC communication, and operation-log synchronization.

> **Status: Experimental.** MeshSync has undergone functional and security-focused testing, but it is not independently security-audited or production-certified.

<p align="center">
  <a href="https://github.com/sponsors/selimstone">
    <img src="https://img.shields.io/badge/Sponsor-Selim%20on%20GitHub-ea4aaa?style=for-the-badge&logo=githubsponsors&logoColor=white" alt="Sponsor on GitHub" />
  </a>
</p>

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

## Architecture and data flow

```mermaid
flowchart LR
    CLI[meshsync-node CLI] --> Core[meshsync-core<br/>operations and causal metadata]
    Core --> Storage[(Local SQLite<br/>operation log)]
    CLI --> Discovery[meshsync-discovery<br/>mDNS / known address]
    Discovery -->|Peer locator only| CLI
    CLI --> Sync[meshsync-sync]
    Sync --> Transport[meshsync-transport<br/>authenticated QUIC]
    Transport <-->|TLS validation, peer allow-list,<br/>fingerprint checks, bounded operation transfer| Peer[Remote MeshSync node]
    Peer --> RemoteStorage[(Peer SQLite<br/>operation log)]
    Storage --> Sync
    Sync -->|Validated sync operations| Storage
```

Each node persists operations locally. Discovery only supplies a possible peer address; it does not establish trust. Nodes authenticate the QUIC connection and apply configured peer identity and certificate checks before exchanging bounded operation-log pages. The CRDT workspace component remains a placeholder, not a completed conflict-resolution engine.

## Build from source

Requires Rust 1.89 or newer (edition 2024; the locked dependency set includes crates with this MSRV), a C compiler, and CMake for native dependencies. On Windows, install Visual Studio C++ Build Tools with the MSVC linker and Windows SDK; VS Code alone is not sufficient.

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

GitHub Actions [run 8](https://github.com/selimstone/meshsync/actions/runs/52511505695) passed on commit `fbe68b5ebad00af35a86b46d8055b374aac4dc7f`:

- Workspace formatting, `cargo check`, tests, package verification for the three publishable crates, Clippy, and `cargo audit`.
- Rust 1.89 MSRV check and test.
- Windows x64 workspace checks/tests and node release build.
- Windows 7 target compilation using the custom `x86_64-win7-windows-msvc` target (compile only).

The QUIC and SQLite transfer integration tests in this repository use loopback addresses. Physical-device QUIC testing has been reported successful by the project owner, but its environment and results are not recorded in this repository and it is not an automated CI test. A Windows 7 runtime test has not been verified; the Windows 7 job demonstrates compilation only. See the [acceptance record](docs/V0.2.0_ACCEPTANCE.md) for the evidence and remaining release gates.

The local developer machine still lacks `link.exe`; Windows compilation and tests were instead completed by the Windows GitHub Actions job.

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