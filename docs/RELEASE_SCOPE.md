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

The project validation record includes:

- Windows 7 executable compatibility check.
- Windows 11 executable compatibility check.
- Physical-device LAN connectivity checks.
- Authenticated QUIC connection validation.
- SQLite operation transfer validation.
- Repeat synchronization and duplicate-operation handling checks.
- Security review.
- GitHub Actions build, quality and security workflow.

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
