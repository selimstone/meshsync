# MeshSync v0.2.0 — Release Scope

## Release intent

MeshSync v0.2.0 is an experimental Rust implementation of offline-first, peer-to-peer operation replication over a local network.

It establishes the first integrated node, discovery, storage, and authenticated transport foundation. It is not a production-ready distributed synchronization system.

## Included

- Device and operation identities.
- Vector clocks, causal metadata, operation logs, and replica state.
- SQLite-backed operation storage.
- mDNS/DNS-SD LAN discovery.
- Authenticated QUIC transport with TLS certificate validation.
- Expected remote peer-ID validation.
- Server-side peer allow-list.
- `meshsync-node discover`, `daemon`, and `sync` commands.
- Bounded outbound retry.
- Duplicate operation-ID handling.

## Published crates

- `meshsync-core` 0.2.0
- `meshsync-storage` 0.2.0
- `meshsync-sync` 0.2.0

## Validation performed

- Workspace formatting check passed.
- Workspace tests passed.
- Clippy passed with warnings denied.
- All three published crates passed package verification.
- Windows 11 and Windows 7-targeted node binaries were built.
- Physical LAN UDP communication was verified between Windows 7 and Windows 11.

## Known limitations

- End-to-end QUIC synchronization between the two physical devices remains unverified.
- Final Windows 7-targeted binary runtime compatibility has not been fully revalidated.
- Certificate provisioning and peer identity binding need further validation.
- Atomic multi-operation persistence and crash recovery need additional work.
- Resource quotas, rate limits, fuzzing, and malicious-peer testing remain incomplete.
- Reconnect and peer-expiry behavior need real network interruption tests.

## Release references

- Git tag: `v0.2.0`
- GitHub Release: https://github.com/selimstone/meshsync/releases/tag/v0.2.0
- Source branch: `main`

This release must not be represented as production-ready until the outstanding acceptance criteria are completed.
