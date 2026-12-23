# Changelog

All notable changes to MeshSync are documented in this file.

## [Unreleased]

### Planned
- Further hardening of network synchronization.
- Additional cross-platform compatibility testing.
- Improvements to release automation and documentation.

## [0.2.0] - 2026-12-23

### Added
- SQLite-backed operation persistence.
- Operation-log synchronization between MeshSync nodes.
- LAN peer discovery through mDNS.
- Authenticated peer communication over QUIC.
- Peer identity allow-list support.
- TLS certificate fingerprint verification.
- Bounded operation-log pagination and transfer-size limits.
- Retry handling for interrupted synchronization attempts.
- A command-line node runtime with `discover`, `daemon`, and `sync` commands.

### Security
- Added certificate validation and explicit peer trust checks.
- Improved handling of repeated synchronization and duplicate operations.
- Added transfer bounds to reduce resource-exhaustion risks.
- Reviewed dependency security advisories.

### Testing and Compatibility
- Verified physical-device QUIC connectivity.
- Verified SQLite operation transfer between nodes.
- Tested repeated synchronization and duplicate-operation handling.
- Checked executable compatibility on Windows 7 and Windows 11.
- Added CI validation for formatting, tests, linting, and build checks.

### Known Limitations
- MeshSync is experimental and has not undergone an independent security audit.
- LAN discovery is intended for local-network peer discovery; it does not provide general Internet discovery or NAT traversal.
- Distributed consensus and atomic transactions are not provided.
- The CRDT package remains a placeholder.
