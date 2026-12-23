# meshsync-sync

In-process anti-entropy and operation synchronization primitives for MeshSync.

This crate provides synchronization logic and causal-delivery abstractions used by the MeshSync workspace.

## Usage

Add the crate to your project:

\\\	oml
[dependencies]
meshsync-sync = "0.2"
\\\

API documentation:

- https://docs.rs/meshsync-sync/latest/meshsync_sync/

Refer to the generated API documentation for exact types, method signatures, error behavior and synchronization report fields.

## Scope

This crate provides synchronization primitives. The node runtime, network discovery, authenticated QUIC transport and local database integration are separate workspace responsibilities.

## Limitations

Do not interpret operation synchronization as a guarantee of distributed transactions, automatic conflict resolution for arbitrary application data or production-grade consensus.

## Status

Part of the MeshSync experimental workspace.
