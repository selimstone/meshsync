use crate::{AntiEntropy, SyncDelta};
use meshsync_core::{OperationLogError, Replica, ReplicaError};
use meshsync_storage::{SqliteStorage, StorageError};
use thiserror::Error;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SyncReport {
    pub operations_sent_to_a: usize,
    pub operations_sent_to_b: usize,
    pub duplicates_skipped: usize,
}

impl SyncReport {
    pub fn total_transferred(&self) -> usize {
        self.operations_sent_to_a + self.operations_sent_to_b
    }
}

#[derive(Debug, Error)]
pub enum SyncError {
    #[error(transparent)]
    Replica(#[from] ReplicaError),

    #[error(transparent)]
    Storage(#[from] StorageError),
}

#[derive(Debug, Default)]
pub struct SyncEngine;

impl SyncEngine {
    pub fn new() -> Self {
        Self
    }

    // Existing in-memory synchronization API.

    pub fn sync_one_way(source: &Replica, target: &mut Replica) -> Result<usize, SyncError> {
        let delta = AntiEntropy::compute_delta(source, target);
        Self::apply_delta(target, delta).map(|(transferred, _)| transferred)
    }

    pub fn sync_bidirectional(
        replica_a: &mut Replica,
        replica_b: &mut Replica,
    ) -> Result<SyncReport, SyncError> {
        let delta_a_to_b = AntiEntropy::compute_delta(replica_a, replica_b);
        let delta_b_to_a = AntiEntropy::compute_delta(replica_b, replica_a);

        let (sent_to_b, duplicates_b) = Self::apply_delta(replica_b, delta_a_to_b)?;

        let (sent_to_a, duplicates_a) = Self::apply_delta(replica_a, delta_b_to_a)?;

        Ok(SyncReport {
            operations_sent_to_a: sent_to_a,
            operations_sent_to_b: sent_to_b,
            duplicates_skipped: duplicates_a + duplicates_b,
        })
    }

    // Persistent SQLite synchronization API.

    /// Transfers operations from one SQLite database to another.
    pub fn sync_store_one_way(
        source: &SqliteStorage,
        target: &mut SqliteStorage,
    ) -> Result<SyncReport, SyncError> {
        let operations = source.list_operations()?;

        let (transferred, duplicates) = Self::apply_store_delta(target, operations)?;

        Ok(SyncReport {
            operations_sent_to_a: 0,
            operations_sent_to_b: transferred,
            duplicates_skipped: duplicates,
        })
    }

    /// Synchronizes two SQLite databases in both directions.
    ///
    /// Both operation lists are read before applying either direction.
    pub fn sync_stores_bidirectional(
        store_a: &mut SqliteStorage,
        store_b: &mut SqliteStorage,
    ) -> Result<SyncReport, SyncError> {
        let operations_a = store_a.list_operations()?;
        let operations_b = store_b.list_operations()?;

        let (sent_to_b, duplicates_b) = Self::apply_store_delta(store_b, operations_a)?;

        let (sent_to_a, duplicates_a) = Self::apply_store_delta(store_a, operations_b)?;

        Ok(SyncReport {
            operations_sent_to_a: sent_to_a,
            operations_sent_to_b: sent_to_b,
            duplicates_skipped: duplicates_a + duplicates_b,
        })
    }

    fn apply_store_delta(
        target: &mut SqliteStorage,
        operations: Vec<meshsync_core::Operation>,
    ) -> Result<(usize, usize), SyncError> {
        let mut transferred = 0;
        let mut duplicates = 0;

        for operation in operations {
            if target.get_operation(&operation.id)?.is_some() {
                duplicates += 1;
                continue;
            }

            match target.save_operation(&operation) {
                Ok(()) => transferred += 1,
                Err(StorageError::DuplicateOperation(_)) => {
                    duplicates += 1;
                }
                Err(error) => return Err(error.into()),
            }
        }

        Ok((transferred, duplicates))
    }

    fn apply_delta(target: &mut Replica, delta: SyncDelta) -> Result<(usize, usize), SyncError> {
        let mut transferred = 0;
        let mut duplicates = 0;

        for operation in delta.operations {
            match target.receive_operation(operation) {
                Ok(()) => transferred += 1,
                Err(ReplicaError::Log(OperationLogError::DuplicateOperation)) => {
                    duplicates += 1;
                }
                Err(error) => return Err(error.into()),
            }
        }

        Ok((transferred, duplicates))
    }
}
