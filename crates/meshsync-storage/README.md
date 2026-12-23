# meshsync-storage

SQLite-backed persistence and operation-log storage for MeshSync.

This crate provides the storage layer used by MeshSync nodes to persist operation data locally.

## Usage

Add the crate to your project:

\\\	oml
[dependencies]
meshsync-storage = "0.2"
\\\

API documentation:

- https://docs.rs/meshsync-storage/latest/meshsync_storage/

Use the generated API documentation for exact constructors, database configuration, query methods, pagination behavior and error handling.

## Scope

The storage package is responsible for local persistence. Network discovery, QUIC transport and peer authentication are handled by other workspace packages.

## Operational guidance

- Back up databases before migration or experimental testing.
- Use filesystem permissions to protect database contents.
- Do not place sensitive production data in test databases.
- Treat synchronization and persistence as separate concerns.

## Status

Part of the MeshSync experimental workspace. Review the project-level limitations before production use.
