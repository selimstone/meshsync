mod common;

use common::test_identities;
use meshsync_core::{DeviceId, Replica};
use meshsync_storage::SqliteStorage;
use meshsync_transport::{QuicEndpoint, TransportConfig, receive_store, send_store};
use std::net::SocketAddr;

#[tokio::test]
async fn transfers_sqlite_operations_over_mutually_authenticated_quic() {
    let (server_identity, client_identity) = test_identities();
    let bind: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let server = QuicEndpoint::server(bind, &server_identity, TransportConfig::default()).unwrap();
    let client = QuicEndpoint::client(bind, &client_identity, TransportConfig::default()).unwrap();
    let server_address = server.local_address().unwrap();

    let server_task = tokio::spawn(async move {
        let connection = server.accept().await.unwrap();
        let mut target = SqliteStorage::in_memory().unwrap();
        let first_report = receive_store(&connection, &mut target).await.unwrap();
        let second_report = receive_store(&connection, &mut target).await.unwrap();
        (
            first_report,
            second_report,
            target.list_operations().unwrap(),
        )
    });

    let source = SqliteStorage::in_memory().unwrap();
    let mut replica = Replica::new(DeviceId::new());
    let first = replica
        .create_operation("profile/name", b"MeshSync".to_vec())
        .unwrap();
    let second = replica
        .create_operation("profile/city", b"Van".to_vec())
        .unwrap();
    source.save_operation(&first).unwrap();
    source.save_operation(&second).unwrap();

    let connection = client.connect(server_address, "localhost").await.unwrap();
    let sent = send_store(&connection, &source).await.unwrap();
    let repeated = send_store(&connection, &source).await.unwrap();
    let (received, repeated_received, operations) = server_task.await.unwrap();

    assert_eq!(sent.operations_processed, 2);
    assert_eq!(sent.operations_stored, 2);
    assert_eq!(sent.duplicates_skipped, 0);
    assert_eq!(received.operations_stored, 2);
    assert_eq!(repeated.operations_stored, 0);
    assert_eq!(repeated.duplicates_skipped, 2);
    assert_eq!(repeated_received.operations_stored, 0);
    assert_eq!(repeated_received.duplicates_skipped, 2);
    assert_eq!(operations.len(), 2);
    assert!(operations.contains(&first));
    assert!(operations.contains(&second));
}
