# MeshSync Node User Guide

This guide covers a direct LAN transfer between two MeshSync nodes. The `sync` command sends the initiating node's SQLite operation log to the daemon; it does not pull remote operations or reconcile both databases automatically.

## Requirements

- Rust 1.89 or newer (edition 2024; see the workspace `rust-version`), a C compiler, and CMake for native dependencies. On Windows, install Visual Studio C++ Build Tools with the MSVC linker and Windows SDK. The standard Windows build uses the installed stable toolchain.
- For deployment, two nodes with reachable IPv4 addresses and permission to send/receive UDP.
- A CA-issued certificate and private key for each node, plus the CA certificate trusted by both nodes. MeshSync does not generate or distribute credentials.
- OpenSSL for the optional certificate preparation commands below.

Keep the CA private key and each node's private key secret. Only distribute each node's leaf certificate and the CA certificate as required.

## Certificate files

For each node, prepare:

| File | Encoding | Meaning |
|---|---|---|
| Leaf certificate | DER | Node certificate, signed by the trusted CA |
| Private key | PKCS#8 DER | Private key corresponding to that leaf certificate |
| Trusted CA | DER | CA certificate used to validate both peers |

Leaf certificates must chain to the trusted CA and include both `serverAuth` and `clientAuth` extended key usages, since either node can be the TLS server or client. The daemon certificate needs a DNS Subject Alternative Name matching the `--server-name` used by its client. Peer IDs and certificate fingerprints are separate checks: each daemon allow-lists the remote peer ID and that peer's leaf-certificate SHA-256 fingerprint.

### Optional OpenSSL example

Run these commands in a protected directory on a machine used to issue test credentials. Create the CA once. Keep `ca.key` offline and do not copy it to either node.

```powershell
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:3072 -out .\ca.key
openssl req -x509 -new -key .\ca.key -sha256 -days 3650 -out .\ca.pem `
  -subj "/CN=MeshSync Test CA" `
  -addext "basicConstraints=critical,CA:TRUE" `
  -addext "keyUsage=critical,keyCertSign,cRLSign"
openssl x509 -in .\ca.pem -outform DER -out .\ca-cert.der
```

For each node, use its actual peer ID as the certificate name. This example creates the `node-a` identity; repeat with `node-b` and its own key, CSR, extension file, and output names.

```powershell
openssl genpkey -algorithm RSA -pkeyopt rsa_keygen_bits:2048 -out .\node-a-key.pem
openssl req -new -key .\node-a-key.pem -out .\node-a.csr -subj "/CN=node-a"
@"
basicConstraints=critical,CA:FALSE
keyUsage=critical,digitalSignature
extendedKeyUsage=serverAuth,clientAuth
subjectAltName=DNS:node-a
"@ | Set-Content -Encoding ascii .\node-a.ext
openssl x509 -req -in .\node-a.csr -CA .\ca.pem -CAkey .\ca.key `
  -CAcreateserial -out .\node-a-cert.pem -days 365 -sha256 -extfile .\node-a.ext
openssl x509 -in .\node-a-cert.pem -outform DER -out .\node-a-cert.der
openssl pkcs8 -topk8 -nocrypt -in .\node-a-key.pem -outform DER -out .\node-a-key.der
```

Copy `node-a-cert.der`, `node-a-key.der`, and `ca-cert.der` to node A. Give node B only its own leaf certificate/private key and the trusted CA DER file. Calculate each leaf pin from its DER file:

```powershell
(Get-FileHash .\node-a-cert.der -Algorithm SHA256).Hash.ToLowerInvariant()
```

The value is 64 hexadecimal characters. Exchange the pins over a trusted out-of-band channel. This example is for test setups; use your organization's certificate issuance and key-management process for managed deployments.

## Build and inspect commands

From the repository root:

```powershell
cargo build --release -p meshsync-node
.\target\release\meshsync-node.exe --help
.\target\release\meshsync-node.exe discover --help
.\target\release\meshsync-node.exe daemon --help
.\target\release\meshsync-node.exe sync --help
```

## LAN transfer

The examples assume:

- Node A has LAN address `192.168.1.10`, peer ID and certificate name `node-a`.
- Node B has peer ID and certificate name `node-b`.
- Both nodes trust the same CA.
- Node A's UDP port `46321` is reachable from node B.
- Paths, addresses, fingerprints, and peer IDs are replaced with actual values.

On node A, permit inbound UDP on the daemon port in Windows Defender Firewall (run elevated):

```powershell
New-NetFirewallRule -DisplayName "MeshSync QUIC UDP 46321" `
  -Direction Inbound -Protocol UDP -LocalPort 46321 -Action Allow
```

Start the daemon on node A. The fingerprint after `node-b=` must be the SHA-256 pin of node B's DER leaf certificate:

```powershell
.\target\release\meshsync-node.exe daemon `
  --peer-id node-a `
  --advertise-ip 192.168.1.10 `
  --bind 0.0.0.0:46321 `
  --database C:\MeshSync\node-a.sqlite `
  --certificate C:\MeshSync\certs\node-a-cert.der `
  --private-key C:\MeshSync\certs\node-a-key.der `
  --trusted-ca C:\MeshSync\certs\ca-cert.der `
  --allow-peer node-b `
  --allow-peer-fingerprint node-b=NODE_B_SHA256
```

From node B, send its operation log to node A. Replace `NODE_A_SHA256` with node A's leaf-certificate fingerprint:

```powershell
.\target\release\meshsync-node.exe sync `
  --peer-id node-b `
  --expected-peer-id node-a `
  --expected-peer-fingerprint NODE_A_SHA256 `
  --address 192.168.1.10:46321 `
  --server-name node-a `
  --database C:\MeshSync\node-b.sqlite `
  --certificate C:\MeshSync\certs\node-b-cert.der `
  --private-key C:\MeshSync\certs\node-b-key.der `
  --trusted-ca C:\MeshSync\certs\ca-cert.der
```

The client uses the address for UDP routing and `--server-name` for TLS DNS-name validation; `node-a` must therefore be in node A's certificate SAN. On success, the command prints processed, stored, and duplicate operation counts. Re-running the command is safe for duplicate operation IDs.

To inspect mDNS advertisements, run `discover` on either node:

```powershell
.\target\release\meshsync-node.exe discover --timeout-seconds 8
```

Discovery only locates peers; it does not authenticate them or automatically populate the `sync` command. Use the discovered IPv4 address and port explicitly, and still configure the expected ID, DNS name, trusted CA, and fingerprint.

To transfer in the reverse direction, configure node B as a daemon allowing node A's ID and certificate fingerprint, then run `sync` from node A to node B. Each transfer is initiated by the sending node and is one-way.

## Network and troubleshooting

- Allow the daemon's configured UDP port inbound on the receiving computer and through any network ACL. With the default bind, the port is UDP `46321`; change the firewall rule if `--bind` uses another port.
- mDNS discovery is local-link only and may be blocked by firewall policy, Wi-Fi client isolation, VLAN boundaries, or multicast filtering. It is not required when using a known reachable address.
- Both nodes need the issuing CA in `--trusted-ca`. Verify server `--server-name` matches the server certificate DNS SAN, and use the exact DER leaf certificate to calculate the fingerprint.
- A peer ID must match the configured allow-list/expected ID, and the corresponding pin must belong to that peer's certificate.
- A connection timeout usually points to a wrong address/port, UDP firewall block, routing issue, or an offline daemon. `Test-NetConnection` tests TCP and does not verify QUIC/UDP reachability.
- Certificate-chain or name errors occur during TLS setup; pin or peer-ID errors are reported after the TLS connection is established. Use the exact error text from both nodes to distinguish them.
- Discovery output is untrusted locator data. Do not treat it as an authenticated peer.

## Windows 7 compatibility

Rust edition 2024 itself requires Rust 1.85, but this workspace declares Rust 1.89 because the locked `rusqlite` 0.44 dependency requires 1.89. `rcgen` and `proptest` used in tests require Rust 1.88. The normal `x86_64-pc-windows-msvc` target is documented by Rust as requiring Windows 10 or later ([Rust MSVC target requirements](https://doc.rust-lang.org/nightly/rustc/platform-support/windows-msvc.html)); the Windows 7 target is the separate Tier 3 `x86_64-win7-windows-msvc` target. It is built with nightly Rust, `rust-src`, `-Z build-std=std,panic_abort`, static CRT, and an MSVC linker/Windows SDK. This target is not a stable-toolchain or runtime-compatibility guarantee.

The [vendored Quinn UDP Windows backend](../vendor/quinn-udp/src/windows.rs) dynamically resolves Winsock `WSARecvMsg` with `WSAIoctl`; its source returns `Unsupported` if the function is unavailable. `WSARecvMsg` is a Vista-and-later API, so Windows 7 has the required baseline API. ECN is best-effort, and the backend falls back to one-at-a-time UDP sends if GSO is unavailable; GRO is disabled by default. This source-level inspection does not prove that the full locked dependency set, AWS-LC, mDNS, or the executable works on Windows 7.

No Windows 7 runtime test is recorded. Treat Windows 7 as unverified until the exact release binary is run on a supported, patched Windows 7 x64 machine and LAN discovery plus authenticated UDP transfer are exercised there.

## Windows build troubleshooting

The MSVC Rust target needs Microsoft's `link.exe`; Rust and VS Code do not provide it. If Cargo reports `link.exe not found`, install Visual Studio Build Tools with the **Desktop development with C++** workload, an MSVC x64 toolset, and a Windows SDK. Install CMake as needed for native dependencies. Open an **x64 Native Tools Command Prompt** or **Developer PowerShell for VS**, then check:

```powershell
Get-Command link.exe
Get-Command cl.exe
```

Both commands should resolve before running `cargo check` or `cargo test`. The GitHub Actions Windows jobs initialize this environment using `ilammy/msvc-dev-cmd`.

## Scope and safety

- The current node command transfers from sender to receiver; it is not a bidirectional replication service or a distributed transaction system.
- No automatic NAT traversal, relay, or Internet-wide discovery is provided.
- Protect private keys and SQLite files. Back up databases before testing.
- MeshSync remains experimental and is not independently security-audited or production-certified.

See [Architecture](ARCHITECTURE.md), [Release Scope](RELEASE_SCOPE.md), and the [v0.2.0 acceptance record](V0.2.0_ACCEPTANCE.md).
