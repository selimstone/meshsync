mod common;

use common::test_identities;
use meshsync_transport::{QuicEndpoint, TransportConfig, WireMessage};
use std::net::SocketAddr;

#[tokio::test]
async fn mutually_authenticated_quic_connection_exchanges_messages() {
    let (server_identity, client_identity) = test_identities();
    let bind: SocketAddr = "127.0.0.1:0".parse().unwrap();
    let server = QuicEndpoint::server(bind, &server_identity, TransportConfig::default()).unwrap();
    let client = QuicEndpoint::client(bind, &client_identity, TransportConfig::default()).unwrap();
    let server_address = server.local_address().unwrap();

    let server_task = tokio::spawn(async move {
        let connection = server.accept().await.unwrap();
        let remote_peer = connection.receive_handshake().await.unwrap();
        assert_eq!(remote_peer.peer_id.as_str(), "mesh-client");
        connection
            .send_handshake(meshsync_transport::PeerId::new("mesh-server").unwrap())
            .await
            .unwrap();
        match connection.receive_message().await.unwrap() {
            WireMessage::Ping { nonce } => {
                connection
                    .send_message(&WireMessage::Pong { nonce })
                    .await
                    .unwrap();
            }
            other => panic!("unexpected message: {other:?}"),
        }

        // Do not drop the last QUIC connection handle until the client has
        // received the Pong and sent this application-level acknowledgement.
        match connection.receive_message().await.unwrap() {
            WireMessage::Ping { nonce: 43 } => {}
            other => panic!("expected final acknowledgement, received {other:?}"),
        }
    });

    let connection = client.connect(server_address, "localhost").await.unwrap();
    connection
        .send_handshake(meshsync_transport::PeerId::new("mesh-client").unwrap())
        .await
        .unwrap();
    let server_peer = connection.receive_handshake().await.unwrap();
    assert_eq!(server_peer.peer_id.as_str(), "mesh-server");
    connection
        .send_message(&WireMessage::Ping { nonce: 42 })
        .await
        .unwrap();
    assert_eq!(
        connection.receive_message().await.unwrap(),
        WireMessage::Pong { nonce: 42 }
    );
    connection
        .send_message(&WireMessage::Ping { nonce: 43 })
        .await
        .unwrap();
    server_task.await.unwrap();
}

#[test]
fn rejects_invalid_peer_identifiers() {
    assert!(meshsync_transport::PeerId::new("node-01.local").is_ok());
    assert!(meshsync_transport::PeerId::new("contains spaces").is_err());
    assert!(meshsync_transport::PeerId::new("").is_err());
}
