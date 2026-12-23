# MeshSync Architecture

## Overview

MeshSync is organized as a set of Rust workspace crates and a node runtime. Its v0.2.0 design combines operation identity, causal metadata, persistent storage, LAN discovery, and authenticated QUIC transport.

## Workspace layers

- `meshsync-core`: device identities, operation IDs, operation records, vector clocks, and replica state.
- `meshsync-crdt`: experimental CRDT-related structures.
- `meshsync-storage`: SQLite-backed operation-log persistence.
- `meshsync-sync`: anti-entropy, operation comparison, and synchronization primitives.
- `meshsync-discovery`: mDNS/DNS-SD peer advertisement and browsing.
- `meshsync-transport`: QUIC transport, TLS configuration, peer identity checks, and operation transfer.
- `meshsync-node`: foreground node runtime exposing `discover`, `daemon`, and `sync`.

## Network flow

1. A node starts its daemon with its peer ID, bind address, database, certificate, private key, trusted CA, and allowed peer IDs.
2. The daemon advertises its LAN address through mDNS/DNS-SD.
3. A second node discovers the advertised peer.
4. The connecting node establishes a QUIC connection with TLS certificate validation.
5. The client checks its expected server peer ID after the handshake.
6. The receiving node enforces its peer-ID allow-list.
7. The sync process transfers operation-log data and stores accepted operations in SQLite.

Discovery records are untrusted hints. They are not proof of identity and do not replace TLS validation or peer authorization.

## Identity and certificates

The current node runtime consumes DER-encoded certificates, a PKCS#8 DER private key, and a trusted CA certificate.

The connecting side supplies a server name that must match the server certificate's DNS SAN. Private keys must remain local and must never be committed to the repository.

## Reliability

Outbound sync uses bounded exponential retry. Duplicate operation IDs are handled idempotently by the synchronization/storage path.

## Known limitations

- Physical-device end-to-end QUIC synchronization is not yet verified.
- Atomic multi-operation transactions and crash recovery need further validation.
- Resource quotas and rate limits are not yet complete.
- Malicious-peer, fuzz, reconnect, and network-interruption testing remain outstanding.
- mDNS does not provide NAT traversal or discovery across routed subnets/VLANs.
- The node runtime is a foreground process, not a Windows Service installer.
- The implementation is experimental and is not production-ready.
