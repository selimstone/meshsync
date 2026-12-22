pub mod causality;
pub mod identity;
pub mod log;
pub mod operation;
pub mod replica;

pub use causality::{ClockRelation, VectorClock, VectorClockError};
pub use identity::{DeviceId, OperationId};
pub use log::{OperationLog, OperationLogError};
pub use operation::Operation;
pub use replica::{Replica, ReplicaError, ReplicaState};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_ids_are_unique() {
        let first = DeviceId::new();
        let second = DeviceId::new();

        assert_ne!(first, second);
    }

    #[test]
    fn operation_ids_are_unique() {
        let first = OperationId::new();
        let second = OperationId::new();

        assert_ne!(first, second);
    }

    #[test]
    fn vector_clock_increments_device_counter() {
        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        assert_eq!(clock.tick(device).unwrap(), 1);
        assert_eq!(clock.tick(device).unwrap(), 2);
        assert_eq!(clock.tick(device).unwrap(), 3);

        assert_eq!(clock.get(&device), 3);
    }

    #[test]
    fn vector_clock_compares_before_and_after() {
        let device = DeviceId::new();

        let mut first = VectorClock::new();
        let mut second = VectorClock::new();

        first.tick(device).unwrap();
        second.merge(&first);
        second.tick(device).unwrap();

        assert_eq!(first.compare(&second), ClockRelation::Before);
        assert_eq!(second.compare(&first), ClockRelation::After);
    }

    #[test]
    fn vector_clock_detects_equal_clocks() {
        let device = DeviceId::new();

        let mut first = VectorClock::new();
        let mut second = VectorClock::new();

        first.tick(device).unwrap();
        second.tick(device).unwrap();

        assert_eq!(first.compare(&second), ClockRelation::Equal);
    }

    #[test]
    fn vector_clock_detects_concurrent_clocks() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut first = VectorClock::new();
        let mut second = VectorClock::new();

        first.tick(device_a).unwrap();
        second.tick(device_b).unwrap();

        assert_eq!(first.compare(&second), ClockRelation::Concurrent);
    }

    #[test]
    fn vector_clock_merge_preserves_maximum_counters() {
        let device_a = DeviceId::new();
        let device_b = DeviceId::new();

        let mut first = VectorClock::new();
        let mut second = VectorClock::new();

        first.tick(device_a).unwrap();
        first.tick(device_a).unwrap();

        second.tick(device_a).unwrap();
        second.tick(device_b).unwrap();

        first.merge(&second);

        assert_eq!(first.get(&device_a), 2);
        assert_eq!(first.get(&device_b), 1);
    }

    #[test]
    fn operation_contains_expected_data_and_causal_context() {
        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let operation = Operation::new(device, "user/name", b"Selim".to_vec(), &mut clock).unwrap();

        assert_eq!(operation.origin, device);
        assert_eq!(operation.key, "user/name");
        assert_eq!(operation.value, b"Selim");
        assert_eq!(operation.causal_context.get(&device), 1);
        assert!(operation.timestamp > 0);
    }

    #[test]
    fn sequential_operations_preserve_causal_history() {
        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let first = Operation::new(device, "user/name", b"Selim".to_vec(), &mut clock).unwrap();

        let second = Operation::new(device, "user/name", b"New Name".to_vec(), &mut clock).unwrap();

        assert_eq!(first.causal_context.get(&device), 1);
        assert_eq!(second.causal_context.get(&device), 2);

        assert_eq!(
            first.causal_context.compare(&second.causal_context),
            ClockRelation::Before
        );
    }

    #[test]
    fn operation_log_appends_operations() {
        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let operation = Operation::new(device, "user/name", b"Selim".to_vec(), &mut clock).unwrap();

        let mut log = OperationLog::new();

        assert!(log.append(operation).is_ok());
        assert_eq!(log.len(), 1);
        assert!(!log.is_empty());
    }

    #[test]
    fn operation_log_rejects_duplicates() {
        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let operation = Operation::new(device, "user/name", b"Selim".to_vec(), &mut clock).unwrap();

        let duplicate = operation.clone();
        let mut log = OperationLog::new();

        assert!(log.append(operation).is_ok());

        assert_eq!(
            log.append(duplicate),
            Err(OperationLogError::DuplicateOperation)
        );

        assert_eq!(log.len(), 1);
    }

    #[test]
    fn operation_log_preserves_insertion_order() {
        let device = DeviceId::new();
        let mut clock = VectorClock::new();
        let mut log = OperationLog::new();

        let first = Operation::new(device, "key/1", b"one".to_vec(), &mut clock).unwrap();

        let second = Operation::new(device, "key/2", b"two".to_vec(), &mut clock).unwrap();

        log.append(first.clone()).unwrap();
        log.append(second.clone()).unwrap();

        assert_eq!(log.operations()[0].id, first.id);
        assert_eq!(log.operations()[1].id, second.id);
    }

    #[test]
    fn operation_log_can_find_operation_by_id() {
        let device = DeviceId::new();
        let mut clock = VectorClock::new();

        let operation = Operation::new(
            device,
            "user/email",
            b"test@example.com".to_vec(),
            &mut clock,
        )
        .unwrap();

        let id = operation.id;
        let mut log = OperationLog::new();

        log.append(operation).unwrap();

        assert!(log.get(&id).is_some());
        assert_eq!(log.get(&id).unwrap().key, "user/email");
    }
}
