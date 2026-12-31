# MeshSync

Deneysel, Rust tabanlı ve yerel ağlar için tasarlanmış offline-first eşler arası veri çoğaltma sistemi.

[English](README.md) · **Türkçe** · [Deutsch](README.de.md)

0.2.x sürüm hattı SQLite tabanlı işlem kalıcılığı, LAN eş keşfi, kimliği doğrulanmış QUIC iletişimi ve işlem günlüğü eşitlemesini içerir.

> **Durum: Deneysel.** MeshSync işlevsel ve güvenlik odaklı testlerden geçti; ancak bağımsız güvenlik denetimi yapılmadı ve üretim için sertifikalandırılmadı.

## Özellikler

- Cihaz ve işlem kimlikleri
- Vector clock ve nedensellik metaverisi
- İşlem günlükleri ve replica durumu
- SQLite tabanlı kalıcı işlem saklama
- mDNS/DNS-SD ile LAN üzerinde eş keşfi
- TLS sertifika doğrulamalı, kimliği doğrulanmış QUIC aktarımı
- Açıkça tanımlanmış eş kimliği izin listeleri
- SHA-256 sertifika parmak izi doğrulaması
- Sınırlandırılmış işlem günlüğü sayfalama ve aktarım boyutu
- Kesintili eşitleme için yeniden deneme
- Tekrarlanan eşitlemede yinelenen işlemlerin ele alınması

## Yayınlanmış Rust crate'leri

| Crate | Sürüm | Açıklama |
|---|---:|---|
| `meshsync-core` | `0.2.1` | Kimlikler, işlemler, vector clock ve replica durumu |
| `meshsync-storage` | `0.2.2` | SQLite tabanlı kalıcılık |
| `meshsync-sync` | `0.2.1` | İşlem eşitleme bileşenleri |

```bash
cargo add meshsync-core
cargo add meshsync-storage
cargo add meshsync-sync
```

## Workspace bileşenleri

| Bileşen | Sorumluluk |
|---|---|
| `meshsync-core` | Kimlik, işlem, vector clock ve replica durumu |
| `meshsync-crdt` | Deneysel CRDT workspace bileşeni |
| `meshsync-storage` | SQLite kalıcılığı |
| `meshsync-sync` | İşlem eşitleme |
| `meshsync-discovery` | mDNS/DNS-SD ile eş keşfi |
| `meshsync-transport` | Kimliği doğrulanmış QUIC aktarımı |
| `meshsync-node` | Node çalışma zamanı ve CLI |

## Mimari ve veri akışı

```mermaid
flowchart LR
    CLI[meshsync-node CLI] --> Core[meshsync-core<br/>işlemler ve nedensellik metaverisi]
    Core --> Storage[(Yerel SQLite<br/>işlem günlüğü)]
    CLI --> Discovery[meshsync-discovery<br/>mDNS / bilinen adres]
    Discovery -->|Yalnızca eş adresi bulucu| CLI
    CLI --> Sync[meshsync-sync]
    Sync --> Transport[meshsync-transport<br/>kimliği doğrulanmış QUIC]
    Transport <-->|TLS, eş izin listesi, parmak izi ve sınırlı işlem aktarımı| Peer[Uzak MeshSync node'u]
    Peer --> Remote[(Eşin SQLite işlem günlüğü)]
    Storage --> Sync
    Sync -->|Doğrulanmış eşitleme işlemleri| Storage
```

Her node işlemleri yerel SQLite veritabanında saklar. Keşif yalnızca olası eş adresini bulur; güven oluşturmaz. İşlem günlükleri aktarılmadan önce QUIC bağlantısı doğrulanır ve yapılandırılmış eş kimliği/sertifika kontrolleri uygulanır. CRDT workspace bileşeni hâlen bir placeholder'dır; tamamlanmış bir conflict-resolution motoru değildir.

## Kaynaktan derleme

Rust 1.89 veya üzeri (edition 2024), C derleyicisi ve native bağımlılıklar için CMake gerekir. Windows'ta MSVC linker ve Windows SDK içeren Visual Studio C++ Build Tools kurun; yalnızca VS Code yeterli değildir.

```bash
cargo fmt --all -- --check
cargo check --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo build --release -p meshsync-node
```

## Node kullanımı

Node çalışma zamanı üç komut sağlar:

- `discover` — yerel ağdaki MeshSync eşlerini bulur.
- `daemon` — node'u duyurur ve doğrulanmış QUIC aktarımlarını kabul eder.
- `sync` — beklenen bir eşe bağlanıp işlem günlüklerini eşitler.

Windows'ta derleyip seçenekleri inceleyin:

```powershell
cargo build --release -p meshsync-node
.\target\release\meshsync-node.exe --help
.\target\release\meshsync-node.exe discover --help
.\target\release\meshsync-node.exe daemon --help
.\target\release\meshsync-node.exe sync --help
```

Kurulum ve yapılandırma için [node çalışma zamanı kılavuzuna](docs/USER_GUIDE.md) bakın.

## Güvenlik

MeshSync; TLS doğrulamalı QUIC, sertifika zinciri ve sunucu adı doğrulaması, açık eş izin listeleri, SHA-256 sertifika parmak izi sabitleme, sınırlandırılmış işlem aktarımı ve yinelenen işlem kontrolü içerir.

Keşif metaverisi kimlik doğrulaması değildir. Private key'leri koruyun, eş kimliklerini doğrulayın, güvenilir sertifikaları yapılandırın ve ağ erişimini güvenilir eşlerle sınırlandırın. Private key, üretim sertifikası, veritabanı dosyası veya secret'ları Git'e eklemeyin. Ayrıntılar: [SECURITY.md](SECURITY.md).

## Doğrulama

Depoda biçimlendirme, `cargo check`, testler, yayımlanabilir crate kontrolleri, Clippy ve `cargo audit` için GitHub Actions iş akışları bulunur. v0.2.0 kabul kaydı kanıtları ve kalan sürüm koşullarını açıklar: [kabul kaydı](docs/V0.2.0_ACCEPTANCE.md).

QUIC/SQLite entegrasyon testleri loopback adreslerini kullanır. Fiziksel cihaz testi otomatik CI testi değildir ve ortam/sonuçları repoda kayıtlı değildir. Windows 7 işi yalnızca derlemeyi doğrular; çalışma zamanı testi doğrulanmamıştır.

## Bilinen sınırlamalar

- İnternet genelinde eş keşfi veya otomatik NAT geçişi yoktur.
- Dağıtık konsensüs veya atomik çoklu-node transaction'ları yoktur.
- CRDT bileşeni deneysel/placeholder durumundadır.
- Hassas veya kritik iş yükleri için üretime uygunluk garantisi verilmez.
- Bağımlılık denetiminde bakımı yapılmayan `bincode` 1.3.x uyarısı raporlanmıştır.

## Belgeler

- [Kullanıcı kılavuzu](docs/USER_GUIDE.md)
- [Mimari](docs/ARCHITECTURE.md)
- [Sürüm kapsamı](docs/RELEASE_SCOPE.md)
- [v0.2.0 kabul kaydı](docs/V0.2.0_ACCEPTANCE.md)
- [Değişiklik günlüğü](CHANGELOG.md)
- [Güvenlik politikası](SECURITY.md)

## Lisans

Apache-2.0. Ayrıntılar için [LICENSE](LICENSE) dosyasına bakın.
