# meshsync-core

Core data model and identity primitives for MeshSync.

This crate provides the foundational types used by the workspace, including device and operation identity, vector-clock metadata, operation-log abstractions and replica state.

## Usage

Add the crate to your project:

\\\	oml
[dependencies]
meshsync-core = "0.2"
\\\

Consult the generated Rust API documentation for the exact constructors, methods, error types and module organization:

- https://docs.rs/meshsync-core/latest/meshsync_core/

## Scope

This crate is the shared foundation for higher-level persistence, synchronization and transport components. It does not itself provide LAN discovery or a network transport.

## Status

Part of the MeshSync experimental workspace. Review the API and project security limitations before production use.
