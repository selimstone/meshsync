use crate::SyncEngine;
use meshsync_core::{DeviceId, Replica};
use meshsync_storage::SqliteStorage;

fn create_operation(key: &str, value: &[u8]) -> meshsync_core::Operation {
    let mut replica = Replica::new(DeviceId::new());
    replica
        .create_operation(key, value.to_vec())
        .expect("operation should be created")
}

#[test]
fn one_way_sync_transfers_operations() {
    let source = SqliteStorage::in_memory().unwrap();
    let mut target = SqliteStorage::in_memory().unwrap();

    source
        .save_operation(&create_operation("user/name", b"Selim"))
        .unwrap();

    source
        .save_operation(&create_operation("user/city", b"Van"))
        .unwrap();

    let report = SyncEngine::sync_store_one_way(&source, &mut target).unwrap();

    assert_eq!(report.operations_sent_to_b, 2);
    assert_eq!(report.operations_sent_to_a, 0);
    assert_eq!(report.duplicates_skipped, 0);
    assert_eq!(target.operation_count().unwrap(), 2);
}

#[test]
fn bidirectional_sync_transfers_missing_operations() {
    let mut store_a = SqliteStorage::in_memory().unwrap();
    let mut store_b = SqliteStorage::in_memory().unwrap();

    store_a
        .save_operation(&create_operation("from/a", b"A"))
        .unwrap();

    store_b
        .save_operation(&create_operation("from/b", b"B"))
        .unwrap();

    let report = SyncEngine::sync_stores_bidirectional(&mut store_a, &mut store_b).unwrap();

    assert_eq!(report.operations_sent_to_a, 1);
    assert_eq!(report.operations_sent_to_b, 1);
    assert_eq!(report.total_transferred(), 2);

    assert_eq!(store_a.operation_count().unwrap(), 2);
    assert_eq!(store_b.operation_count().unwrap(), 2);
}

#[test]
fn repeated_sync_does_not_duplicate_operations() {
    let source = SqliteStorage::in_memory().unwrap();
    let mut target = SqliteStorage::in_memory().unwrap();

    source
        .save_operation(&create_operation("document/title", b"MeshSync"))
        .unwrap();

    let first = SyncEngine::sync_store_one_way(&source, &mut target).unwrap();

    let second = SyncEngine::sync_store_one_way(&source, &mut target).unwrap();

    assert_eq!(first.operations_sent_to_b, 1);
    assert_eq!(second.operations_sent_to_b, 0);
    assert_eq!(second.duplicates_skipped, 1);
    assert_eq!(target.operation_count().unwrap(), 1);
}

#[test]
fn synchronized_operation_keeps_its_original_identity_and_data() {
    let source = SqliteStorage::in_memory().unwrap();
    let mut target = SqliteStorage::in_memory().unwrap();

    let operation = create_operation("document/content", b"Hello MeshSync");
    let original_id = operation.id;

    source.save_operation(&operation).unwrap();

    SyncEngine::sync_store_one_way(&source, &mut target).unwrap();

    let received = target.get_operation(&original_id).unwrap().unwrap();

    assert_eq!(received, operation);
}

#[test]
fn empty_stores_sync_without_transfers() {
    let mut store_a = SqliteStorage::in_memory().unwrap();
    let mut store_b = SqliteStorage::in_memory().unwrap();

    let report = SyncEngine::sync_stores_bidirectional(&mut store_a, &mut store_b).unwrap();

    assert_eq!(report.total_transferred(), 0);
    assert_eq!(report.duplicates_skipped, 0);
}
