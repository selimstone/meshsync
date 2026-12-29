# MeshSync Release Scope

## Included

- Rust workspace and shared core types.
- Device and operation identity.
- Vector-clock and causal metadata primitives.
- SQLite-backed operation persistence.
- Operation-log synchronization primitives.
- Local-network peer discovery.
- Authenticated QUIC node communication.
- Peer allow-list and certificate fingerprint verification.
- Bounded transfer and retry protections.
- Node executable commands for discovery, daemon operation and synchronization.

## Validation completed

The last recorded successful CI run validated:

- Workspace formatting, tests, Clippy and dependency audit on Ubuntu.
- Windows x64 release compilation.
- Compilation for the Windows 7 target using nightly Rust.
- QUIC/TLS identity and SQLite transfer tests using loopback.

See the [acceptance record](V0.2.0_ACCEPTANCE.md) for the CI run and limitations. Physical-device LAN connectivity and Windows 7 runtime behavior are not established by these checks.

The project owner has separately reported successful physical-device QUIC testing; the test setup and results are not yet recorded here. Windows 7 runtime behavior remains unverified.

## Not included / not guaranteed

- Internet-wide peer discovery.
- NAT traversal or relay infrastructure.
- Distributed consensus.
- Arbitrary application-level conflict resolution.
- Distributed atomic multi-operation transactions.
- Production-grade service management.
- Exhaustive adversarial security assurance.
- A completed CRDT implementation.

## Release posture

MeshSync remains experimental. Successful project tests are evidence for the tested configurations only; they are not a blanket production-readiness guarantee.
