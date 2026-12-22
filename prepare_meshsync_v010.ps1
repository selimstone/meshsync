[CmdletBinding()]
param(
    [string]$ProjectRoot = "C:\Projeler\meshsync"
)

$ErrorActionPreference = "Stop"
Set-StrictMode -Version Latest

function Write-Step([string]$Message) {
    Write-Host "`n==> $Message" -ForegroundColor Cyan
}

function Write-Ok([string]$Message) {
    Write-Host "[OK] $Message" -ForegroundColor Green
}

function Ensure-Directory([string]$RelativePath) {
    $path = Join-Path $ProjectRoot $RelativePath
    New-Item -ItemType Directory -Force -Path $path | Out-Null
}

function Write-FileIfMissing([string]$RelativePath, [string]$Content) {
    $path = Join-Path $ProjectRoot $RelativePath
    $directory = Split-Path $path -Parent
    New-Item -ItemType Directory -Force -Path $directory | Out-Null

    if (-not (Test-Path $path)) {
        Set-Content -Path $path -Value $Content -Encoding utf8
        Write-Ok "Created $RelativePath"
    }
    else {
        Write-Host "[KEEP] Existing file preserved: $RelativePath" -ForegroundColor Yellow
    }
}

function Backup-File([string]$Path) {
    if (Test-Path $Path) {
        $backup = "$Path.meshsync-v010.bak"
        if (-not (Test-Path $backup)) {
            Copy-Item $Path $backup
            Write-Ok "Backup: $backup"
        }
    }
}

if (-not (Test-Path (Join-Path $ProjectRoot "Cargo.toml"))) {
    throw "Cargo.toml was not found. ProjectRoot is incorrect: $ProjectRoot"
}

Push-Location $ProjectRoot
try {
    Write-Step "Checking workspace and creating a safety backup"
    $rootManifest = Join-Path $ProjectRoot "Cargo.toml"
    Backup-File $rootManifest

    $vectorClockPath = Join-Path $ProjectRoot "crates\meshsync-core\src\causality\vector_clock.rs"
    $replicaPath = Join-Path $ProjectRoot "crates\meshsync-core\src\replica\replica.rs"

    if (-not (Test-Path $vectorClockPath)) {
        throw "Missing expected Core file: crates/meshsync-core/src/causality/vector_clock.rs"
    }
    if (-not (Test-Path $replicaPath)) {
        throw "Missing expected Core file: crates/meshsync-core/src/replica/replica.rs"
    }

    Backup-File $vectorClockPath
    Backup-File $replicaPath

    Write-Step "Adding complete vector-clock dependency helpers"
    $vectorSource = Get-Content $vectorClockPath -Raw

    if ($vectorSource -notmatch 'pub fn dependencies_before\s*\(') {
        $anchor = '    pub fn is_empty(&self) -> bool {'
        if (-not $vectorSource.Contains($anchor)) {
            throw "Could not find insertion point in vector_clock.rs. No source was changed in this step."
        }

        $methods = @'
    /// Returns the causal dependencies that must exist before an operation
    /// from `device` can be applied. The operation's own event is excluded.
    pub fn dependencies_before(&self, device: DeviceId) -> Self {
        let mut dependencies = self.clone();

        if let Some(counter) = dependencies.counters.get(&device).copied() {
            if counter <= 1 {
                dependencies.counters.remove(&device);
            } else {
                dependencies.counters.insert(device, counter - 1);
            }
        }

        dependencies
    }

'@
        $vectorSource = $vectorSource.Replace($anchor, $methods + $anchor)
        Set-Content -Path $vectorClockPath -Value $vectorSource -Encoding utf8
        Write-Ok "VectorClock::dependencies_before added"
    }
    else {
        Write-Host "[KEEP] dependencies_before already exists" -ForegroundColor Yellow
    }

    Write-Step "Removing synthetic local ticks on remote operation receipt"
    $replicaSource = Get-Content $replicaPath -Raw

    if ($replicaSource.Contains('next_clock.tick(self.id)?;')) {
        $replicaSource = $replicaSource.Replace(
            '        next_clock.tick(self.id)?;' + "`r`n",
            ''
        ).Replace(
            '        next_clock.tick(self.id)?;' + "`n",
            ''
        )
        Set-Content -Path $replicaPath -Value $replicaSource -Encoding utf8
        Write-Ok "Remote receive no longer increments the receiving device's local event counter"
    }
    else {
        Write-Host "[CHECK] No synthetic receive tick found; Replica source preserved" -ForegroundColor Yellow
    }

    Write-Step "Creating causal-delivery module"
    Ensure-Directory "crates\meshsync-sync\src\causal"

    $causalDelivery = @'
use crate::causal::PendingOperations;
use meshsync_core::{Operation, Replica, ReplicaError};

/// Delivers operations only after all events in their causal context
/// (excluding the operation itself) are present on the receiving replica.
#[derive(Debug, Default)]
pub struct CausalDelivery {
    pending: PendingOperations,
}

impl CausalDelivery {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn pending(&self) -> &PendingOperations {
        &self.pending
    }

    pub fn receive(
        &mut self,
        replica: &mut Replica,
        operation: Operation,
    ) -> Result<bool, ReplicaError> {
        if !Self::is_ready(replica, &operation) {
            self.pending.insert(operation);
            return Ok(false);
        }

        replica.receive_operation(operation)?;
        self.process_pending(replica)?;
        Ok(true)
    }

    fn is_ready(replica: &Replica, operation: &Operation) -> bool {
        let dependencies = operation
            .causal_context
            .dependencies_before(operation.origin);

        replica.clock().dominates(&dependencies)
    }

    pub fn process_pending(
        &mut self,
        replica: &mut Replica,
    ) -> Result<usize, ReplicaError> {
        let mut applied = 0;

        loop {
            let ready = self
                .pending
                .operations()
                .into_iter()
                .find(|operation| Self::is_ready(replica, operation));

            let Some(operation) = ready else {
                break;
            };

            self.pending.remove(&operation.id);
            replica.receive_operation(operation)?;
            applied += 1;
        }

        Ok(applied)
    }
}
'@

    $pendingOperations = @'
use meshsync_core::{Operation, OperationId};
use std::collections::HashMap;

/// In-memory queue for operations whose causal dependencies have not arrived.
#[derive(Debug, Default)]
pub struct PendingOperations {
    operations: HashMap<OperationId, Operation>,
}

impl PendingOperations {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn insert(&mut self, operation: Operation) -> bool {
        let id = operation.id;
        if self.operations.contains_key(&id) {
            return false;
        }

        self.operations.insert(id, operation);
        true
    }

    pub fn remove(&mut self, id: &OperationId) -> Option<Operation> {
        self.operations.remove(id)
    }

    pub fn contains(&self, id: &OperationId) -> bool {
        self.operations.contains_key(id)
    }

    pub fn len(&self) -> usize {
        self.operations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }

    pub fn operations(&self) -> Vec<Operation> {
        self.operations.values().cloned().collect()
    }
}
'@

    $causalMod = @'
mod causal_delivery;
mod pending_operations;

pub use causal_delivery::CausalDelivery;
pub use pending_operations::PendingOperations;
'@

    # These are owned by this preparation script, so update them to the canonical version.
    Set-Content -Path (Join-Path $ProjectRoot "crates\meshsync-sync\src\causal\causal_delivery.rs") -Value $causalDelivery -Encoding utf8
    Set-Content -Path (Join-Path $ProjectRoot "crates\meshsync-sync\src\causal\pending_operations.rs") -Value $pendingOperations -Encoding utf8
    Set-Content -Path (Join-Path $ProjectRoot "crates\meshsync-sync\src\causal\mod.rs") -Value $causalMod -Encoding utf8

    $syncLibPath = Join-Path $ProjectRoot "crates\meshsync-sync\src\lib.rs"
    $syncLib = Get-Content $syncLibPath -Raw
    if ($syncLib -notmatch 'pub mod causal;') {
        Add-Content -Path $syncLibPath -Value "`r`npub mod causal;`r`npub use causal::{CausalDelivery, PendingOperations};" -Encoding utf8
        Write-Ok "Causal module exported from meshsync-sync"
    }
    else {
        Write-Host "[KEEP] Causal module already exported" -ForegroundColor Yellow
    }

    Write-Step "Marking unfinished architecture crates as experimental"
    $experimental = @{
        "crates\meshsync-crdt\src\experimental.rs" = @'
/// MeshSync CRDT crate status.
///
/// This module is an explicit placeholder for the v0.1 architecture.
/// No production CRDT implementation is provided yet.
pub const STATUS: &str = "EXPERIMENTAL - not production-ready";
pub const IMPLEMENTED: bool = false;
'@
        "crates\meshsync-storage\src\experimental.rs" = @'
/// MeshSync storage crate status.
///
/// Durable SQLite persistence and recovery are planned but are not
/// implemented by this placeholder.
pub const STATUS: &str = "EXPERIMENTAL - in-memory core only";
pub const IMPLEMENTED: bool = false;
'@
        "crates\meshsync-transport\src\experimental.rs" = @'
/// MeshSync transport crate status.
///
/// Network transport (including QUIC) and peer connections are planned
/// but are not implemented by this placeholder.
pub const STATUS: &str = "EXPERIMENTAL - no network transport";
pub const IMPLEMENTED: bool = false;
'@
    }

    foreach ($entry in $experimental.GetEnumerator()) {
        Write-FileIfMissing $entry.Key $entry.Value
        $manifestDir = Split-Path (Join-Path $ProjectRoot $entry.Key) -Parent
        $libPath = Join-Path $manifestDir "lib.rs"
        if (Test-Path $libPath) {
            $libText = Get-Content $libPath -Raw
            if ($libText -notmatch 'pub mod experimental;') {
                Backup-File $libPath
                Add-Content -Path $libPath -Value "`r`npub mod experimental;" -Encoding utf8
                Write-Ok "Experimental status module exported: $libPath"
            }
        }
    }

    Write-Step "Creating crate-level package descriptions"
    $crateReadmes = @{
        "crates\meshsync-core\README.md" = "# meshsync-core`n`nCore identity, operation, vector-clock, log, and replica primitives for MeshSync.`n`nStatus: early development; review API and limitations before production use."
        "crates\meshsync-sync\README.md" = "# meshsync-sync`n`nLocal anti-entropy and synchronization primitives for MeshSync.`n`nStatus: experimental. Network protocol, durable queues, and complete adversarial causal-delivery validation are not yet production-ready."
        "crates\meshsync-crdt\README.md" = "# meshsync-crdt`n`nReserved for MeshSync CRDT implementations.`n`nStatus: experimental placeholder; no production CRDT implementation is included yet."
        "crates\meshsync-storage\README.md" = "# meshsync-storage`n`nReserved for durable MeshSync persistence.`n`nStatus: experimental placeholder; SQLite persistence and recovery are not implemented yet."
        "crates\meshsync-transport\README.md" = "# meshsync-transport`n`nReserved for MeshSync peer transport.`n`nStatus: experimental placeholder; QUIC, discovery, and network transfer are not implemented yet."
    }

    foreach ($entry in $crateReadmes.GetEnumerator()) {
        Write-FileIfMissing $entry.Key $entry.Value
    }

    Write-Step "Writing v0.1.0 release scope and architecture documentation"
    $releaseScope = @'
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
'@
    Write-FileIfMissing "docs\RELEASE_SCOPE.md" $releaseScope

    $architecture = @'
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
'@
    Write-FileIfMissing "docs\ARCHITECTURE.md" $architecture

    $contributing = @'
# Contributing

1. Open an issue describing the problem or proposal.
2. Keep changes focused and add tests for behavioral changes.
3. Run `cargo fmt --all`, `cargo check --workspace`, and `cargo test --workspace`.
4. Do not claim experimental modules are production-ready.
5. Include compatibility and migration notes for public API changes.
'@
    Write-FileIfMissing "CONTRIBUTING.md" $contributing

    $security = @'
# Security Policy

MeshSync v0.1.0 is an early-stage project and is not recommended for sensitive or production workloads. Network transport and security controls are not yet implemented. Do not send confidential data through this prototype.

Please report suspected vulnerabilities privately to the repository maintainers before public disclosure. Add a maintainer contact or GitHub Security Advisories configuration before announcing a supported security-response process.
'@
    Write-FileIfMissing "SECURITY.md" $security

    $changelog = @'
# Changelog

## [0.1.0] - Unreleased

- Initial early-development release scope.
- Core identity, operation, vector-clock, log, and replica foundations.
- In-process anti-entropy and synchronization prototype.
- Experimental markers for CRDT, storage, and transport layers.

This version is not a production-ready network replication system.
'@
    Write-FileIfMissing "CHANGELOG.md" $changelog

    $rootReadme = @'
# MeshSync

**MeshSync** is an early-stage Rust project exploring offline-first, peer-to-peer data replication.

> v0.1.0 is an experimental development release. It is not yet a production-ready distributed synchronization system.

## Workspace
- `meshsync-core` — identity, operations, vector clocks, logs, and replica state.
- `meshsync-sync` — in-process anti-entropy and synchronization prototype.
- `meshsync-crdt` — experimental placeholder.
- `meshsync-storage` — experimental placeholder; SQLite persistence is not implemented.
- `meshsync-transport` — experimental placeholder; network transport is not implemented.
- `meshsync-cli` — command-line application; see its current implementation.

## Current capabilities
- Create local operations.
- Track causal metadata with vector clocks.
- Preserve concurrent values in replica state.
- Compute missing-operation deltas.
- Exchange operations between in-process replicas.

## Not yet implemented
- Durable SQLite persistence and crash recovery.
- QUIC networking and peer discovery.
- Production CRDT algorithms.
- Authentication, encryption, and protocol negotiation.
- Production hardening and comprehensive adversarial testing.

## Build
Requires a Rust stable toolchain.

```bash
cargo fmt --all
cargo check --workspace
cargo test --workspace
```

## Status
See [Release Scope](docs/RELEASE_SCOPE.md) and [Architecture](docs/ARCHITECTURE.md).

## License
Apache-2.0. See [LICENSE](LICENSE).
'@
    Write-FileIfMissing "README.md" $rootReadme

    Write-Step "Creating a release checklist"
    $checklist = @'
# MeshSync v0.1.0 Release Checklist

- [ ] Review all source changes and backups.
- [ ] `cargo fmt --all -- --check`
- [ ] `cargo check --workspace`
- [ ] `cargo test --workspace`
- [ ] Inspect CLI behavior and help output.
- [ ] Run `cargo package --workspace --list` and resolve packaging errors.
- [ ] Review each crate README, license inclusion, metadata, and package contents.
- [ ] Confirm repository URL, authors, description, keywords, and categories in manifests.
- [ ] Review public API and known limitations.
- [ ] Verify no secrets, tokens, local paths, or `.env` files are committed.
- [ ] Commit the release candidate.
- [ ] Push to GitHub and create tag `v0.1.0`.
- [ ] Publish only crates that are genuinely useful, compile, and have valid metadata.
- [ ] Verify docs.rs build after crates.io publication.
- [ ] Update portfolio only after the release is publicly accessible.
- [ ] Product Hunt launch is a separate marketing step, not part of the code release.
'@
    Write-FileIfMissing "docs\RELEASE_CHECKLIST.md" $checklist

    Write-Step "Preparation completed"
    Write-Host "No tests, package publishing, Git push, or release tag were run/created." -ForegroundColor Yellow
    Write-Host "Next commands (run separately):" -ForegroundColor Cyan
    Write-Host "  cargo fmt --all"
    Write-Host "  cargo check --workspace"
    Write-Host "  cargo test --workspace"
    Write-Host "  cargo package --workspace --list"
    Write-Host "`nReview .meshsync-v010.bak backups before committing." -ForegroundColor Yellow
}
finally {
    Pop-Location
}
