use crate::{AntiEntropy, SyncDelta};
use meshsync_core::{OperationLogError, Replica, ReplicaError};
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
}

#[derive(Debug, Default)]
pub struct SyncEngine;

impl SyncEngine {
    pub fn new() -> Self {
        Self
    }

    pub fn sync_one_way(source: &Replica, target: &mut Replica) -> Result<usize, SyncError> {
        let delta = AntiEntropy::compute_delta(source, target);
        Self::apply_delta(target, delta).map(|(transferred, _)| transferred)
    }

    pub fn sync_bidirectional(
        replica_a: &mut Replica,
        replica_b: &mut Replica,
    ) -> Result<SyncReport, SyncError> {
        // İki yönün delta'sını aktarım başlamadan önce hesapla.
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

    fn apply_delta(target: &mut Replica, delta: SyncDelta) -> Result<(usize, usize), SyncError> {
        let mut transferred = 0;
        let mut duplicates = 0;

        for operation in delta.operations {
            match target.receive_operation(operation) {
                Ok(()) => transferred += 1,
                Err(ReplicaError::Log(OperationLogError::DuplicateOperation)) => duplicates += 1,
                Err(error) => return Err(error.into()),
            }
        }

        Ok((transferred, duplicates))
    }
}
