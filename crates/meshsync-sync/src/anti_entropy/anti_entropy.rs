use meshsync_core::{Operation, OperationId, Replica};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SyncDelta {
    pub operations: Vec<Operation>,
}

impl SyncDelta {
    pub fn new(operations: Vec<Operation>) -> Self {
        Self { operations }
    }

    pub fn len(&self) -> usize {
        self.operations.len()
    }

    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }
}

#[derive(Debug, Default)]
pub struct AntiEntropy;

impl AntiEntropy {
    pub fn new() -> Self {
        Self
    }

    pub fn compute_delta(source: &Replica, target: &Replica) -> SyncDelta {
        let known_ids: HashSet<OperationId> = target
            .log()
            .operations()
            .iter()
            .map(|operation| operation.id)
            .collect();

        let missing_operations = source
            .log()
            .operations()
            .iter()
            .filter(|operation| !known_ids.contains(&operation.id))
            .cloned()
            .collect();

        SyncDelta::new(missing_operations)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use meshsync_core::DeviceId;
    #[test]
    fn empty_replicas_produce_empty_delta() {
        let replica_a = Replica::new(DeviceId::new());
        let replica_b = Replica::new(DeviceId::new());

        let delta = AntiEntropy::compute_delta(&replica_a, &replica_b);

        assert!(delta.is_empty());
    }

    #[test]
    fn delta_contains_missing_operations() {
        let mut source = Replica::new(DeviceId::new());
        let target = Replica::new(DeviceId::new());

        source
            .create_operation("user/name", b"Selim".to_vec())
            .unwrap();
        source.create_operation("user/age", b"25".to_vec()).unwrap();

        let delta = AntiEntropy::compute_delta(&source, &target);

        assert_eq!(delta.len(), 2);
    }

    #[test]
    fn delta_excludes_operations_already_known_by_target() {
        let mut source = Replica::new(DeviceId::new());
        let mut target = Replica::new(DeviceId::new());

        let operation = source
            .create_operation("user/name", b"Selim".to_vec())
            .unwrap();

        target.receive_operation(operation).unwrap();

        source.create_operation("user/age", b"25".to_vec()).unwrap();

        let delta = AntiEntropy::compute_delta(&source, &target);

        assert_eq!(delta.len(), 1);
        assert_eq!(delta.operations[0].key, "user/age");
    }

    #[test]
    fn fully_synchronized_replicas_produce_empty_delta() {
        let mut source = Replica::new(DeviceId::new());
        let mut target = Replica::new(DeviceId::new());

        let operation = source
            .create_operation("document/title", b"MeshSync".to_vec())
            .unwrap();

        target.receive_operation(operation).unwrap();

        let delta = AntiEntropy::compute_delta(&source, &target);

        assert!(delta.is_empty());
    }

    #[test]
    fn delta_preserves_source_operation_order() {
        let mut source = Replica::new(DeviceId::new());
        let target = Replica::new(DeviceId::new());

        source.create_operation("first", b"1".to_vec()).unwrap();
        source.create_operation("second", b"2".to_vec()).unwrap();
        source.create_operation("third", b"3".to_vec()).unwrap();

        let delta = AntiEntropy::compute_delta(&source, &target);

        assert_eq!(delta.operations[0].key, "first");
        assert_eq!(delta.operations[1].key, "second");
        assert_eq!(delta.operations[2].key, "third");
    }

    #[test]
    fn delta_does_not_modify_either_replica() {
        let mut source = Replica::new(DeviceId::new());
        let target = Replica::new(DeviceId::new());

        source.create_operation("key", b"value".to_vec()).unwrap();

        let source_log_len = source.log().len();
        let target_log_len = target.log().len();

        let source_clock = source.clock().clone();
        let target_clock = target.clock().clone();

        let _delta = AntiEntropy::compute_delta(&source, &target);

        assert_eq!(source.log().len(), source_log_len);
        assert_eq!(target.log().len(), target_log_len);
        assert_eq!(source.clock(), &source_clock);
        assert_eq!(target.clock(), &target_clock);
    }
}
