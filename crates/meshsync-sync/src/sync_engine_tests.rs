use crate::SyncEngine;
use meshsync_core::{DeviceId, Replica};

#[test]
fn one_way_sync_transfers_missing_operations() {
    let mut source = Replica::new(DeviceId::new());
    let mut target = Replica::new(DeviceId::new());

    source.create_operation("name", b"Selim".to_vec()).unwrap();
    source.create_operation("age", b"25".to_vec()).unwrap();

    let transferred = SyncEngine::sync_one_way(&source, &mut target).unwrap();

    assert_eq!(transferred, 2);
    assert_eq!(target.log().len(), 2);
}

#[test]
fn bidirectional_sync_transfers_operations_both_ways() {
    let mut replica_a = Replica::new(DeviceId::new());
    let mut replica_b = Replica::new(DeviceId::new());

    replica_a
        .create_operation("name", b"Selim".to_vec())
        .unwrap();
    replica_b.create_operation("city", b"Van".to_vec()).unwrap();

    let report = SyncEngine::sync_bidirectional(&mut replica_a, &mut replica_b).unwrap();

    assert_eq!(report.operations_sent_to_a, 1);
    assert_eq!(report.operations_sent_to_b, 1);
    assert_eq!(report.total_transferred(), 2);

    assert_eq!(replica_a.log().len(), 2);
    assert_eq!(replica_b.log().len(), 2);
}

#[test]
fn repeated_sync_does_not_duplicate_operations() {
    let mut replica_a = Replica::new(DeviceId::new());
    let mut replica_b = Replica::new(DeviceId::new());

    replica_a
        .create_operation("key", b"value".to_vec())
        .unwrap();

    SyncEngine::sync_bidirectional(&mut replica_a, &mut replica_b).unwrap();

    let report = SyncEngine::sync_bidirectional(&mut replica_a, &mut replica_b).unwrap();

    assert_eq!(report.total_transferred(), 0);
    assert_eq!(replica_a.log().len(), 1);
    assert_eq!(replica_b.log().len(), 1);
}

#[test]
fn synchronized_replicas_have_matching_operation_ids() {
    let mut replica_a = Replica::new(DeviceId::new());
    let mut replica_b = Replica::new(DeviceId::new());

    replica_a.create_operation("a", b"1".to_vec()).unwrap();
    replica_a.create_operation("b", b"2".to_vec()).unwrap();
    replica_b.create_operation("c", b"3".to_vec()).unwrap();

    SyncEngine::sync_bidirectional(&mut replica_a, &mut replica_b).unwrap();

    let ids_a: Vec<_> = replica_a
        .log()
        .operations()
        .iter()
        .map(|op| op.id)
        .collect();

    let ids_b: Vec<_> = replica_b
        .log()
        .operations()
        .iter()
        .map(|op| op.id)
        .collect();

    for id in ids_a {
        assert!(ids_b.contains(&id));
    }

    assert_eq!(replica_a.log().len(), replica_b.log().len());
}

#[test]
fn three_replicas_converge_after_sync() {
    let mut replica_a = Replica::new(DeviceId::new());
    let mut replica_b = Replica::new(DeviceId::new());
    let mut replica_c = Replica::new(DeviceId::new());

    replica_a.create_operation("a", b"1".to_vec()).unwrap();
    replica_b.create_operation("b", b"2".to_vec()).unwrap();
    replica_c.create_operation("c", b"3".to_vec()).unwrap();

    SyncEngine::sync_bidirectional(&mut replica_a, &mut replica_b).unwrap();

    SyncEngine::sync_bidirectional(&mut replica_b, &mut replica_c).unwrap();

    SyncEngine::sync_bidirectional(&mut replica_c, &mut replica_a).unwrap();

    SyncEngine::sync_bidirectional(&mut replica_a, &mut replica_b).unwrap();

    assert_eq!(replica_a.log().len(), 3);
    assert_eq!(replica_b.log().len(), 3);
    assert_eq!(replica_c.log().len(), 3);
}
