# MeshSync Architecture

## Workspace layers
- `meshsync-core`: identities, operations, vector clocks, operation log, replica state.
- `meshsync-sync`: anti-entropy, in-process sync, causal-delivery prototype.
- `meshsync-crdt`: reserved for CRDT algorithms; experimental.
- `meshsync-storage`: reserved for SQLite persistence and recovery; experimental.
- `meshsync-transport`: reserved for QUIC and peer communication; experimental.
- `meshsync-cli`: command-line entry point; capabilities must be verified against its current implementation.

## Current data flow
A local write creates an operation and advances the local vector clock. A remote operation is checked for causal readiness by the sync layer, then recorded by the replica. Anti-entropy compares operation IDs and computes missing operations.

## Known limitations
The current implementation is an in-process prototype. It does not yet provide durable storage, network transport, peer discovery, authentication, encryption, protocol negotiation, bounded resource policies, or a complete production-grade CRDT suite.
