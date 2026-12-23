# meshsync-node

A foreground MeshSync node runtime with LAN discovery, authenticated QUIC
receiving, outbound SQLite-log sync, and bounded reconnect retries.

## Certificate files

The current CLI consumes binary DER files (not PEM): one node leaf certificate,
one PKCS#8 DER private key, and one trusted CA certificate. The certificate
must chain to that CA and include the DNS SAN supplied through `--server-name`
on the connecting side. Never put private keys or production certificates in
the repository. Discovery TXT records are hints only; peer acceptance requires
successful QUIC TLS validation and an explicit peer-ID allow-list.

## Commands

```powershell
cargo run -p meshsync-node -- discover --timeout-seconds 8

cargo run -p meshsync-node -- daemon `
  --peer-id node-a `
  --advertise-ip 192.168.1.10 `
  --bind 0.0.0.0:46321 `
  --database .\node-a.sqlite `
  --certificate .\certs\node-a-cert.der `
  --private-key .\certs\node-a-key.der `
  --trusted-ca .\certs\mesh-ca.der `
  --allow-peer node-b

cargo run -p meshsync-node -- sync `
  --peer-id node-b `
  --expected-peer-id node-a `
  --address 192.168.1.10:46321 `
  --server-name mesh-node-a.local `
  --database .\node-b.sqlite `
  --certificate .\certs\node-b-cert.der `
  --private-key .\certs\node-b-key.der `
  --trusted-ca .\certs\mesh-ca.der `
  --retries 3
```

`--advertise-ip` must be an address reachable on the LAN. The TLS certificate
SAN must match `--server-name`. Configure Windows Firewall to allow the chosen
UDP port on the trusted private network profile only.

## Scope and limitations

- mDNS/DNS-SD advertises and discovers peers on the same multicast-capable LAN.
- Discovered metadata is untrusted and is never used as an authentication proof.
- The server accepts only peer IDs listed with `--allow-peer`.
- The client checks the expected remote peer ID after TLS and protocol handshake.
- A sync retries with bounded exponential backoff and is idempotent for duplicate
  operation IDs. It does not yet provide atomic multi-operation transactions.
- This is a foreground daemon process, not a Windows Service/SCM installer.
- mDNS does not provide NAT traversal or discovery across routed subnets/VLANs.

## Certificate fingerprint pinning

The daemon requires one `--allow-peer-fingerprint PEER_ID=SHA256` value for every `--allow-peer` entry. The sync command requires `--expected-peer-fingerprint SHA256` for the server leaf certificate. Fingerprints are SHA-256 hashes of the DER-encoded leaf certificate (for example, obtain them with `Get-FileHash <certificate.der> -Algorithm SHA256`). The CA validates the certificate chain; the fingerprint pin binds the authenticated certificate to the configured MeshSync peer ID.

Example daemon options:

```powershell
--allow-peer peer-b --allow-peer-fingerprint "peer-b=<PEER_B_CERT_SHA256>"
```

Example sync option:

```powershell
--expected-peer-id peer-a --expected-peer-fingerprint "<PEER_A_CERT_SHA256>"
```

Keep private keys secret. Certificate fingerprints are public identifiers, not private keys.