# Changelog

All notable MeshSync changes are documented here.

## 0.2.x Release Line — 2026-12-23

### Published Crate Versions

| Crate | Version |
|---|---|
| `meshsync-core` | `0.2.1` |
| `meshsync-storage` | `0.2.2` |
| `meshsync-sync` | `0.2.1` |

### Added

- SQLite-backed operation persistence.
- Operation-log synchronization between peers.
- LAN peer discovery.
- Authenticated QUIC communication.
- Peer identity allow-listing and certificate fingerprint verification.
- Bounded operation-log transfers and transfer-size protections.
- Retry handling for interrupted synchronization.
- Duplicate-operation handling during repeated synchronization.
- Windows compatibility validation.
- Physical-device end-to-end connection testing.

### Improved

- Synchronization reliability and transfer handling.
- Security checks for peer authentication.
- Dependency and workspace validation.
- Documentation and release acceptance records.

### Known Limitations

- MeshSync is experimental software and is not independently security-audited.
- LAN discovery does not provide Internet-wide discovery or NAT traversal.
- Distributed consensus and atomic transactions are not implemented.
- The CRDT package remains a placeholder.

### Release Notes

The published 0.2.x crates represent the current development line. Individual crates use independent patch versions; check each crate's page on crates.io for its exact release.
