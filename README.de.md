# MeshSync

Ein experimentelles, Rust-basiertes Offline-First-Peer-to-Peer-System zur Datenreplikation in lokalen Netzwerken.

[English](README.md) · [Türkçe](README.tr.md) · **Deutsch**

Die Versionsreihe 0.2.x umfasst SQLite-gestützte Operationsspeicherung, LAN-Peer-Erkennung, authentifizierte QUIC-Kommunikation und die Synchronisierung von Operationsprotokollen.

> **Status: Experimentell.** MeshSync wurde funktional und mit Sicherheitsfokus getestet, ist jedoch weder unabhängig sicherheitsgeprüft noch für den Produktionseinsatz zertifiziert.

## Funktionen

- Geräte- und Operationsidentitäten
- Vector Clocks und Kausalitätsmetadaten
- Operationsprotokolle und Replikazustand
- Persistente Operationsspeicherung mit SQLite
- Peer-Erkennung im LAN über mDNS/DNS-SD
- Authentifizierter QUIC-Transport mit TLS-Zertifikatsprüfung
- Explizite Allow-Lists für Peer-Identitäten
- Prüfung von SHA-256-Zertifikatsfingerprints
- Begrenzte Pagination der Operationsprotokolle und Transfergröße
- Wiederholungsversuche bei unterbrochener Synchronisierung
- Behandlung doppelter Operationen bei erneuter Synchronisierung

## Veröffentlichte Rust-Crates

| Crate | Version | Beschreibung |
|---|---:|---|
| `meshsync-core` | `0.2.1` | Identitäten, Operationen, Vector Clocks und Replikazustand |
| `meshsync-storage` | `0.2.2` | Persistenz mit SQLite |
| `meshsync-sync` | `0.2.1` | Bausteine zur Operationssynchronisierung |

```bash
cargo add meshsync-core
cargo add meshsync-storage
cargo add meshsync-sync
```

## Workspace-Komponenten

| Komponente | Aufgabe |
|---|---|
| `meshsync-core` | Identitäten, Operationen, Vector Clocks und Replikazustand |
| `meshsync-crdt` | Experimentelle CRDT-Workspace-Komponente |
| `meshsync-storage` | SQLite-Persistenz |
| `meshsync-sync` | Operationssynchronisierung |
| `meshsync-discovery` | Peer-Erkennung über mDNS/DNS-SD |
| `meshsync-transport` | Authentifizierter QUIC-Transport |
| `meshsync-node` | Node-Laufzeit und CLI |

## Architektur und Datenfluss

```mermaid
flowchart LR
    CLI[meshsync-node CLI] --> Core[meshsync-core<br/>Operationen und Kausalitätsmetadaten]
    Core --> Storage[(Lokales SQLite<br/>Operationsprotokoll)]
    CLI --> Discovery[meshsync-discovery<br/>mDNS / bekannte Adresse]
    Discovery -->|Nur Peer-Adresse| CLI
    CLI --> Sync[meshsync-sync]
    Sync --> Transport[meshsync-transport<br/>authentifiziertes QUIC]
    Transport <-->|TLS-Prüfung, Peer-Allow-List,<br/>Fingerprint und begrenzter Operationstransfer| Peer[Entfernter MeshSync-Node]
    Peer --> Remote[(SQLite-Operationsprotokoll des Peers)]
    Storage --> Sync
    Sync -->|Validierte Sync-Operationen| Storage
```

Jeder Node speichert Operationen lokal in SQLite. Discovery liefert nur eine mögliche Peer-Adresse und begründet kein Vertrauen. Vor dem Austausch begrenzter Operationsprotokoll-Seiten werden die QUIC-Verbindung authentifiziert sowie konfigurierte Peer- und Zertifikatsprüfungen angewendet. Die CRDT-Workspace-Komponente ist weiterhin ein Platzhalter, keine fertige Konfliktlösungs-Engine.

## Aus dem Quellcode bauen

Erforderlich sind Rust 1.89 oder neuer (Edition 2024), ein C-Compiler und CMake für native Abhängigkeiten. Unter Windows Visual Studio C++ Build Tools mit MSVC-Linker und Windows SDK installieren; VS Code allein genügt nicht.

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p meshsync-node
```

## Node verwenden

Die Node-Laufzeit stellt drei Befehle bereit:

- `discover` — MeshSync-Peers im lokalen Netzwerk finden.
- `daemon` — einen Node bekannt machen und authentifizierte QUIC-Transfers annehmen.
- `sync` — eine erwartete Gegenstelle verbinden und Operationsprotokolle synchronisieren.

Unter Windows bauen und Optionen ansehen:

```powershell
cargo build --release -p meshsync-node
.\target\release\meshsync-node.exe --help
.\target\release\meshsync-node.exe discover --help
.\target\release\meshsync-node.exe daemon --help
.\target\release\meshsync-node.exe sync --help
```

Einrichtungs- und Konfigurationsdetails stehen im [Node-Laufzeitleitfaden](docs/USER_GUIDE.md).

## Sicherheit

MeshSync umfasst TLS-authentifiziertes QUIC, Prüfung der Zertifikatskette und des Servernamens, explizite Peer-Allow-Lists, SHA-256-Fingerprint-Pinning, begrenzte Operationsübertragungen und Behandlung doppelter Operationen.

Discovery-Metadaten sind keine Authentifizierung. Private Schlüssel schützen, Peer-Identitäten prüfen, vertrauenswürdige Zertifikate konfigurieren und den Netzwerkzugriff auf vertrauenswürdige Peers beschränken. Keine privaten Schlüssel, Produktionszertifikate, Datenbanken oder Secrets committen. Siehe [SECURITY.md](SECURITY.md).

## Validierung

GitHub-Actions-Workflows prüfen Formatierung, `cargo check`, Tests, veröffentlichbare Crates, Clippy und `cargo audit`. Der [Abnahmebericht für v0.2.0](docs/V0.2.0_ACCEPTANCE.md) dokumentiert Nachweise und verbleibende Freigabekriterien.

Die QUIC-/SQLite-Integrationstests verwenden Loopback-Adressen. Tests mit physischen Geräten sind kein automatisierter CI-Test; Umgebung und Ergebnisse sind nicht im Repository dokumentiert. Der Windows-7-Job bestätigt nur die Kompilierung, kein Laufzeitverhalten.

## Bekannte Einschränkungen

- Keine Peer-Erkennung über das Internet und kein automatisches NAT-Traversal.
- Kein verteilter Konsens und keine atomaren Transaktionen über mehrere Nodes.
- Die CRDT-Komponente ist experimentell und noch ein Platzhalter.
- Keine Produktionsgarantie für sensible oder geschäftskritische Workloads.
- Das Dependency-Audit meldet eine Warnung zu der nicht mehr gepflegten Abhängigkeit `bincode` 1.3.x.

## Dokumentation

- [Benutzerhandbuch](docs/USER_GUIDE.md)
- [Architektur](docs/ARCHITECTURE.md)
- [Release-Umfang](docs/RELEASE_SCOPE.md)
- [Abnahmebericht v0.2.0](docs/V0.2.0_ACCEPTANCE.md)
- [Änderungsprotokoll](CHANGELOG.md)
- [Sicherheitsrichtlinie](SECURITY.md)

## Lizenz

Apache-2.0. Siehe [LICENSE](LICENSE).
