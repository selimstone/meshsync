# meshsync-transport

Authenticated peer-to-peer transport primitives for MeshSync.

## Current implementation

- QUIC endpoints using Quinn and Tokio.
- TLS 1.3 with mutual certificate authentication.
- Explicit trusted CA roots; certificate verification is enabled.
- Versioned protocol messages, peer identifiers, ping/pong and operation frames.
- Bounded message sizes, connection/stream timeouts and a bounded SQLite operation-log transfer.
- Duplicate operation IDs are acknowledged and skipped by the receiver.

## TLS identity inputs

`TlsIdentity::from_der` expects a DER certificate chain, a PKCS#8 DER private key,
and one or more trusted CA certificates in DER form. Each peer should use an
individual leaf certificate signed by a CA trusted by the other peers. The leaf
certificate must be valid for the server name used by the client and include the
appropriate client/server extended key usages.

Never commit private keys or production certificates to source control.

## Basic usage

Create a server endpoint with `QuicEndpoint::server` and a client endpoint with
`QuicEndpoint::client`. The client connects using the DNS name covered by the
server certificate. The server accepts with `accept`; both sides can then use
`send_message` and `receive_message`.

For operation-log transfer, run `receive_store` on the receiving peer while the
other peer runs `send_store`. These functions transfer the current SQLite log;
they do not yet provide distributed conflict resolution, LAN discovery, NAT
traversal, or an atomic multi-operation database transaction.
