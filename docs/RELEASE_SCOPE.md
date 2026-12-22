# MeshSync v0.1.0 — Release Scope

## Release intent
MeshSync is an early-stage Rust project exploring offline-first, peer-to-peer data replication.

## Implemented foundations
- Device and operation identities.
- Vector clocks and causal metadata.
- Operation records and an in-memory operation log.
- Replica state with multi-value conflict preservation.
- Local anti-entropy delta calculation.
- In-process one-way and bidirectional synchronization.
- An in-memory pending-operation queue and causal-delivery prototype.

## Experimental / incomplete
- CRDT crate: placeholder; no production CRDT algorithms.
- Storage crate: placeholder; no SQLite durability or crash recovery.
- Transport crate: placeholder; no QUIC or network communication.
- Peer discovery: not implemented.
- CLI: inspect the current binary; do not claim production functionality unless verified.
- Causal delivery: prototype requiring adversarial, reordered, duplicate, and multi-peer tests.
- Security, authentication, encryption, quotas, and protocol version negotiation: not production-ready.

## Release policy
Do not describe experimental modules as complete. Do not publish crates that do not compile or whose package metadata is invalid. A successful build is not a substitute for correctness, security, or interoperability testing.
