# Security Policy

## Project Status

MeshSync is experimental software. It has undergone security-focused engineering and testing, but it has not received an independent security audit or production security certification.

Do not use MeshSync for sensitive, confidential, regulated, or mission-critical workloads without conducting your own security assessment.

## Supported Versions

MeshSync is under active development. Security fixes are applied to the current development line.

| Version | Security support |
|---|---|
| Current development version (0.2.x) | Best-effort security fixes |
| 0.1.x | Unsupported |

The workspace and published crates may have different patch versions. Refer to each crate's release information for its exact version.

## Reporting a Vulnerability

Please do not disclose suspected vulnerabilities in public GitHub issues.

Use GitHub's private vulnerability reporting feature:

https://github.com/selimstone/meshsync/security/advisories/new

Include the following information where possible:

- A clear description of the vulnerability.
- Affected MeshSync version, crate, and platform.
- Steps to reproduce the issue.
- Expected and actual behavior.
- Potential impact and attack prerequisites.
- Relevant logs or proof-of-concept material, with secrets removed.

Do not include private keys, certificates containing sensitive information, database contents, access tokens, or personal data in your report.

## Security Design

MeshSync includes the following security-related mechanisms:

- TLS-authenticated QUIC communication.
- Certificate-chain validation against a configured trusted CA.
- Server-name validation.
- Explicit peer identity allow-lists.
- SHA-256 certificate fingerprint pinning.
- Bounded operation-log pagination.
- A maximum transfer-size limit.
- Retry and interrupted-transfer handling.
- Duplicate operation handling during repeated synchronization.

These mechanisms provide security controls but do not guarantee protection against every attack or deployment misconfiguration.

## Deployment Responsibilities

Operators should:

- Use certificates issued by a trusted CA.
- Verify peer identities and certificate fingerprints out of band.
- Protect private keys and restrict filesystem access.
- Treat LAN discovery metadata as untrusted.
- Restrict UDP access to trusted peers and required ports.
- Keep operating systems, Rust dependencies, and certificates updated.
- Back up SQLite databases before testing or upgrading.
- Never commit private keys, production certificates, database files, or secrets.

## Known Limitations

- MeshSync is not a production-certified distributed database.
- LAN discovery does not provide Internet-wide discovery or NAT traversal.
- Distributed atomic transactions and consensus are not provided.
- The CRDT workspace package remains a placeholder.
- Security testing does not constitute exhaustive adversarial testing.
- The dependency audit has reported an unmaintained `bincode` 1.3.x dependency warning; this should be reassessed before a future protocol or serialization change.

## Disclosure

Please allow maintainers reasonable time to investigate and address a report before making vulnerability details public.

No fixed response or remediation SLA is currently guaranteed.

Thank you for helping improve MeshSync security.
