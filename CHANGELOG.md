# Changelog

All notable MeshSync changes are documented here.

## Unreleased

### Documentation and validation

- Added the missing node setup guide with certificate, firewall, and two-peer transfer instructions.
- Clarified that the recorded Windows 7 job compiles a target but does not test runtime compatibility, and that existing QUIC integration tests use loopback rather than physical computers.
- Declared Rust 1.89 as the workspace MSRV based on the locked dependency requirements.
- Extended CI with workspace checks, tests, Rust 1.89 MSRV validation, package verification, and explicit Windows MSVC setup.
- Fixed daemon startup ordering so a database-open failure occurs before starting the background mDNS discovery thread.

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
