use crate::{
    DeviceId, Operation, OperationLog, OperationLogError, ReplicaState, VectorClock,
    VectorClockError,
};
use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReplicaError {
    #[error("Operation has an invalid causal context")]
    InvalidCausalContext,

    #[error(transparent)]
    Clock(#[from] VectorClockError),

    #[error(transparent)]
    Log(#[from] OperationLogError),
}

#[derive(Debug)]
pub struct Replica {
    id: DeviceId,
    clock: VectorClock,
    log: OperationLog,
    state: ReplicaState,
}

impl Replica {
    pub fn new(id: DeviceId) -> Self {
        Self {
            id,
            clock: VectorClock::new(),
            log: OperationLog::new(),
            state: ReplicaState::new(),
        }
    }

    pub fn id(&self) -> DeviceId {
        self.id
    }

    pub fn clock(&self) -> &VectorClock {
        &self.clock
    }

    pub fn log(&self) -> &OperationLog {
        &self.log
    }

    pub fn state(&self) -> &ReplicaState {
        &self.state
    }

    pub fn create_operation(
        &mut self,
        key: impl Into<String>,
        value: impl Into<Vec<u8>>,
    ) -> Result<Operation, ReplicaError> {
        let mut next_clock = self.clock.clone();

        let operation = Operation::new(self.id, key, value, &mut next_clock)?;

        self.log.append(operation.clone())?;
        self.state.apply(operation.clone());
        self.clock = next_clock;

        Ok(operation)
    }

    pub fn receive_operation(&mut self, operation: Operation) -> Result<(), ReplicaError> {
        if operation.causal_context.get(&operation.origin) == 0 {
            return Err(ReplicaError::InvalidCausalContext);
        }

        let mut next_clock = self.clock.clone();

        next_clock.merge(&operation.causal_context);
        // Remote operations do not increment the receiving device's local counter.

        self.log.append(operation.clone())?;
        self.state.apply(operation);
        self.clock = next_clock;

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ClockRelation, OperationId};

    #[test]
    fn replica_creates_local_operations() {
        let device = DeviceId::new();
        let mut replica = Replica::new(device);

        let operation = replica
            .create_operation("user/name", b"Selim".to_vec())
            .unwrap();

        assert_eq!(operation.origin, device);
        assert_eq!(replica.log().len(), 1);
        assert_eq!(replica.clock().get(&device), 1);
        assert_eq!(replica.state().versions("user/name").len(), 1);
    }

    #[test]
    fn independent_replicas_create_concurrent_operations() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut replica_a = Replica::new(device_a);
        let mut replica_b = Replica::new(device_b);

        let operation_a = replica_a
            .create_operation("user/name", b"A".to_vec())
            .unwrap();

        let operation_b = replica_b
            .create_operation("user/name", b"B".to_vec())
            .unwrap();

        assert_eq!(
            operation_a
                .causal_context
                .compare(&operation_b.causal_context),
            ClockRelation::Concurrent
        );
    }

    #[test]
    fn receiving_operation_merges_causal_history() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut replica_a = Replica::new(device_a);
        let mut replica_b = Replica::new(device_b);

        let operation_a = replica_a
            .create_operation("document/title", b"First".to_vec())
            .unwrap();

        replica_b.receive_operation(operation_a).unwrap();

        assert_eq!(replica_b.clock().get(&device_a), 1);
        assert_eq!(replica_b.clock().get(&device_b), 0);
        assert_eq!(replica_b.log().len(), 1);
    }

    #[test]
    fn local_operation_after_receive_is_causally_after_remote_operation() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut replica_a = Replica::new(device_a);
        let mut replica_b = Replica::new(device_b);

        let remote_operation = replica_a
            .create_operation("document/title", b"First".to_vec())
            .unwrap();

        replica_b
            .receive_operation(remote_operation.clone())
            .unwrap();

        let local_operation = replica_b
            .create_operation("document/title", b"Second".to_vec())
            .unwrap();

        assert_eq!(
            remote_operation
                .causal_context
                .compare(&local_operation.causal_context),
            ClockRelation::Before
        );
    }

    #[test]
    fn duplicate_operations_are_rejected_without_changing_clock() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut replica_a = Replica::new(device_a);
        let mut replica_b = Replica::new(device_b);

        let operation = replica_a
            .create_operation("key", b"value".to_vec())
            .unwrap();

        replica_b.receive_operation(operation.clone()).unwrap();

        let clock_before = replica_b.clock().clone();

        assert_eq!(
            replica_b.receive_operation(operation),
            Err(ReplicaError::Log(OperationLogError::DuplicateOperation))
        );

        assert_eq!(replica_b.clock(), &clock_before);
        assert_eq!(replica_b.log().len(), 1);
    }

    #[test]
    fn invalid_causal_context_is_rejected() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut replica = Replica::new(device_b);

        let invalid_operation = Operation {
            id: OperationId::new(),
            origin: device_a,
            timestamp: 1,
            key: "key".to_string(),
            value: b"value".to_vec(),
            causal_context: VectorClock::new(),
        };

        assert_eq!(
            replica.receive_operation(invalid_operation),
            Err(ReplicaError::InvalidCausalContext)
        );

        assert!(replica.log().is_empty());
        assert!(replica.clock().is_empty());
        assert!(replica.state().is_empty());
    }

    #[test]
    fn newer_operation_replaces_older_value() {
        let device = DeviceId::new();
        let mut replica = Replica::new(device);

        replica
            .create_operation("user/name", b"Old".to_vec())
            .unwrap();

        replica
            .create_operation("user/name", b"New".to_vec())
            .unwrap();

        let versions = replica.state().versions("user/name");

        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].value, b"New");
    }

    #[test]
    fn concurrent_operations_are_both_preserved() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut replica_a = Replica::new(device_a);
        let mut replica_b = Replica::new(device_b);

        replica_a
            .create_operation("user/name", b"Selim".to_vec())
            .unwrap();

        let operation_b = replica_b
            .create_operation("user/name", b"Ahmet".to_vec())
            .unwrap();

        replica_a.receive_operation(operation_b).unwrap();

        let versions = replica_a.state().versions("user/name");

        assert_eq!(versions.len(), 2);
        assert!(replica_a.state().has_conflict("user/name"));
    }

    #[test]
    fn stale_operation_does_not_replace_newer_value() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut source = Replica::new(device_a);
        let mut receiver = Replica::new(device_b);

        let old = source
            .create_operation("user/name", b"Old".to_vec())
            .unwrap();

        let new = source
            .create_operation("user/name", b"New".to_vec())
            .unwrap();

        receiver.receive_operation(new).unwrap();
        receiver.receive_operation(old).unwrap();

        let versions = receiver.state().versions("user/name");

        assert_eq!(versions.len(), 1);
        assert_eq!(versions[0].value, b"New");
    }
}
