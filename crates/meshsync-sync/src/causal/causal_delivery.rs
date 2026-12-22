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

    pub fn process_pending(&mut self, replica: &mut Replica) -> Result<usize, ReplicaError> {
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
