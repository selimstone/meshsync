mod common;

use meshsync_transport::{QuicEndpoint, TransportConfig};
use std::net::SocketAddr;
use tokio::sync::oneshot;

fn loopback_address() -> SocketAddr {
    "127.0.0.1:0".parse().expect("loopback address")
}

fn different_fingerprint(actual: &str) -> String {
    assert_eq!(actual.len(), 64, "SHA-256 fingerprint must be 64 hex chars");
    let replacement = if actual.starts_with("00") { "01" } else { "00" };
    format!("{replacement}{}", &actual[2..])
}

#[tokio::test]
async fn exposes_authenticated_leaf_certificate_fingerprints_on_both_sides() {
    let (server_identity, client_identity) = common::test_identities();
    let server = QuicEndpoint::server(
        loopback_address(),
        &server_identity,
        TransportConfig::default(),
    )
    .expect("server endpoint");
    let server_address = server.local_address().expect("server address");

    let server_task = tokio::spawn(async move {
        let connection = server.accept().await.expect("accept client");
        connection
            .peer_certificate_sha256()
            .expect("client fingerprint")
    });

    let client = QuicEndpoint::client(
        loopback_address(),
        &client_identity,
        TransportConfig::default(),
    )
    .expect("client endpoint");
    let connection = client
        .connect(server_address, "localhost")
        .await
        .expect("connect to server");
    let server_fingerprint = connection
        .peer_certificate_sha256()
        .expect("server fingerprint");
    let client_fingerprint = server_task.await.expect("server task");

    assert_eq!(server_fingerprint.len(), 64);
    assert_eq!(client_fingerprint.len(), 64);
    assert!(
        server_fingerprint
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    );
    assert!(
        client_fingerprint
            .bytes()
            .all(|byte| byte.is_ascii_hexdigit())
    );
    assert_ne!(server_fingerprint, client_fingerprint);
}

#[tokio::test]
async fn server_rejects_client_with_wrong_certificate_fingerprint() {
    let (server_identity, client_identity, _server_pin, client_pin) =
        common::test_identities_with_fingerprints();
    let wrong_client_pin = different_fingerprint(&client_pin);

    let server = QuicEndpoint::server(
        loopback_address(),
        &server_identity,
        TransportConfig::default(),
    )
    .expect("server endpoint");
    let server_address = server.local_address().expect("server address");

    let expected_client_pin = client_pin.clone();
    let server_task = tokio::spawn(async move {
        let connection = server
            .accept()
            .await
            .expect("accept TLS-authenticated client");
        let actual = connection
            .peer_certificate_sha256()
            .expect("client fingerprint");
        assert_eq!(
            actual, expected_client_pin,
            "test must present the expected valid CA-signed client certificate"
        );
        let error = connection
            .verify_peer_certificate_sha256(&wrong_client_pin)
            .expect_err("server must reject a client whose certificate pin does not match");
        assert!(error.to_string().contains("fingerprint"));
        actual
    });

    let client = QuicEndpoint::client(
        loopback_address(),
        &client_identity,
        TransportConfig::default(),
    )
    .expect("client endpoint");
    let connection = client
        .connect(server_address, "localhost")
        .await
        .expect("TLS handshake succeeds before the application pin check");
    let server_pin_seen_by_client = connection
        .peer_certificate_sha256()
        .expect("server fingerprint");
    assert_eq!(server_pin_seen_by_client.len(), 64);

    let server_observed_client_pin = server_task.await.expect("server rejection task");
    assert_eq!(server_observed_client_pin, client_pin);
}

#[tokio::test]
async fn client_rejects_server_with_wrong_certificate_fingerprint() {
    let (server_identity, client_identity, server_pin, client_pin) =
        common::test_identities_with_fingerprints();
    let wrong_server_pin = different_fingerprint(&server_pin);

    let server = QuicEndpoint::server(
        loopback_address(),
        &server_identity,
        TransportConfig::default(),
    )
    .expect("server endpoint");
    let server_address = server.local_address().expect("server address");
    let (accepted_tx, accepted_rx) = oneshot::channel();
    let (release_tx, release_rx) = oneshot::channel();

    let server_task = tokio::spawn(async move {
        let connection = server
            .accept()
            .await
            .expect("accept TLS-authenticated client");
        let actual_client_pin = connection
            .peer_certificate_sha256()
            .expect("client fingerprint");
        accepted_tx
            .send(actual_client_pin)
            .expect("send accepted client fingerprint");
        let _ = release_rx.await;
    });

    let client = QuicEndpoint::client(
        loopback_address(),
        &client_identity,
        TransportConfig::default(),
    )
    .expect("client endpoint");
    let connection = client
        .connect(server_address, "localhost")
        .await
        .expect("TLS handshake succeeds before the application pin check");

    let actual_server_pin = connection
        .peer_certificate_sha256()
        .expect("server fingerprint");
    assert_eq!(actual_server_pin, server_pin);
    let server_observed_client_pin = accepted_rx.await.expect("server accepted client");
    assert_eq!(server_observed_client_pin, client_pin);

    let error = connection
        .verify_peer_certificate_sha256(&wrong_server_pin)
        .expect_err("client must reject a server whose certificate pin does not match");
    assert!(error.to_string().contains("fingerprint"));

    release_tx.send(()).expect("release server task");
    server_task.await.expect("server task");
}

#[tokio::test]
async fn both_peers_accept_their_correct_certificate_fingerprints() {
    let (server_identity, client_identity, server_pin, client_pin) =
        common::test_identities_with_fingerprints();

    let server = QuicEndpoint::server(
        loopback_address(),
        &server_identity,
        TransportConfig::default(),
    )
    .expect("server endpoint");
    let server_address = server.local_address().expect("server address");

    let expected_client_pin = client_pin.clone();
    let server_task = tokio::spawn(async move {
        let connection = server.accept().await.expect("accept client");
        let actual_client_pin = connection
            .peer_certificate_sha256()
            .expect("client fingerprint");
        assert_eq!(actual_client_pin, expected_client_pin);
        connection
            .verify_peer_certificate_sha256(&expected_client_pin)
            .expect("server accepts the correctly pinned client certificate");
        actual_client_pin
    });

    let client = QuicEndpoint::client(
        loopback_address(),
        &client_identity,
        TransportConfig::default(),
    )
    .expect("client endpoint");
    let connection = client
        .connect(server_address, "localhost")
        .await
        .expect("connect to server");
    let actual_server_pin = connection
        .peer_certificate_sha256()
        .expect("server fingerprint");
    assert_eq!(actual_server_pin, server_pin);
    connection
        .verify_peer_certificate_sha256(&server_pin)
        .expect("client accepts the correctly pinned server certificate");

    let server_observed_client_pin = server_task.await.expect("server verification task");
    assert_eq!(server_observed_client_pin, client_pin);
}
