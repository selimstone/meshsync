# MeshSync Architecture

## Design

MeshSync is organized as a Rust workspace with separate responsibilities for core data types, local persistence, synchronization, discovery, transport and the node runtime.

## Components

### Core

Defines shared identity, operation, vector-clock, operation-log and replica primitives.

### Storage

Provides SQLite-backed persistence for operation data.

### Sync

Contains in-process synchronization and anti-entropy logic, including causal metadata handling.

### Discovery

Provides local-network peer discovery. Discovery metadata is a locator, not proof of identity.

### Transport

Provides authenticated QUIC communication. TLS certificate validation and explicit peer checks establish the connection trust boundary.

### Node

Combines discovery, storage, synchronization and transport into the executable commands used to run and synchronize nodes.

### CRDT

Reserved for future CRDT implementations. It is currently a placeholder and must not be represented as a completed CRDT engine.

## Data flow

1. A node stores operations in its local SQLite database.
2. A peer locates another node through the configured LAN discovery mechanism or a known address.
3. The initiating node establishes an authenticated QUIC connection.
4. Certificate trust, server-name validation and peer identity configuration are applied.
5. The nodes exchange operation-log data using the synchronization protocol.
6. The receiving storage path handles operation identifiers and duplicate operations.

## Trust boundaries

- Discovery data is untrusted.
- Network connections must be authenticated.
- Peer IDs and certificate fingerprints must be configured consistently.
- Private keys must remain protected.
- Database files contain application data and must be access-controlled.

## Non-goals

The current project does not claim to provide Internet-wide discovery, NAT traversal, consensus, arbitrary application-level conflict resolution or distributed atomic transactions.
