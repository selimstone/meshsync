mod common;

use meshsync_transport::{QuicEndpoint, TransportConfig};
use std::net::SocketAddr;

#[tokio::test]
async fn exposes_authenticated_leaf_certificate_fingerprints_on_both_sides() {
    let (server_identity, client_identity) = common::test_identities();
    let server = QuicEndpoint::server(
        "127.0.0.1:0".parse::<SocketAddr>().unwrap(),
        &server_identity,
        TransportConfig::default(),
    )
    .unwrap();
    let server_address = server.local_address().unwrap();

    let server_task = tokio::spawn(async move {
        let connection = server.accept().await.unwrap();
        connection.peer_certificate_sha256().unwrap()
    });

    let client = QuicEndpoint::client(
        "127.0.0.1:0".parse::<SocketAddr>().unwrap(),
        &client_identity,
        TransportConfig::default(),
    )
    .unwrap();
    let connection = client.connect(server_address, "localhost").await.unwrap();
    let server_certificate = connection.peer_certificate_sha256().unwrap();
    let client_certificate = server_task.await.unwrap();

    assert_eq!(server_certificate.len(), 64);
    assert_eq!(client_certificate.len(), 64);
    assert!(
        server_certificate
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    );
    assert!(
        client_certificate
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    );
    assert_ne!(server_certificate, client_certificate);
}
