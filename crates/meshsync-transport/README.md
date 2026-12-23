# meshsync-transport

Authenticated QUIC transport components for MeshSync.

The transport layer provides network communication used by MeshSync nodes. Its security configuration relies on TLS certificate validation and explicit peer identity controls.

## Security configuration

- Use certificates issued by a CA trusted by the communicating nodes.
- Protect PKCS#8 private keys.
- Validate the expected server name.
- Configure allowed peer identities.
- Use certificate fingerprint pinning where required by the node runtime.
- Treat discovery metadata as untrusted input.

## Data transfer

The transport layer supports MeshSync protocol communication and operation-log transfer between nodes. Duplicate operation identifiers are handled by the storage/synchronization path; transport success alone does not imply application-level conflict resolution.

## Limitations

This package does not provide NAT traversal, Internet-wide peer discovery, distributed consensus or general-purpose atomic multi-node transactions.

## Publication

This package is an internal workspace component. Consult its Cargo manifest for publication policy.
