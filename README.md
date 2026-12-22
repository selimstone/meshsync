# MeshSync

**MeshSync** is an early-stage Rust project exploring offline-first, peer-to-peer data replication.

> v0.1.0 is an experimental development release. It is not yet a production-ready distributed synchronization system.

## Workspace
- `meshsync-core` — identity, operations, vector clocks, logs, and replica state.
- `meshsync-sync` — in-process anti-entropy and synchronization prototype.
- `meshsync-crdt` — experimental placeholder.
- `meshsync-storage` — experimental placeholder; SQLite persistence is not implemented.
- `meshsync-transport` — experimental placeholder; network transport is not implemented.
- `meshsync-cli` — command-line application; see its current implementation.

## Current capabilities
- Create local operations.
- Track causal metadata with vector clocks.
- Preserve concurrent values in replica state.
- Compute missing-operation deltas.
- Exchange operations between in-process replicas.

## Not yet implemented
- Durable SQLite persistence and crash recovery.
- QUIC networking and peer discovery.
- Production CRDT algorithms.
- Authentication, encryption, and protocol negotiation.
- Production hardening and comprehensive adversarial testing.

## Build
Requires a Rust stable toolchain.

```bash
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

## Status
See [Release Scope](docs/RELEASE_SCOPE.md) and [Architecture](docs/ARCHITECTURE.md).

## License
Apache-2.0. See [LICENSE](LICENSE).
