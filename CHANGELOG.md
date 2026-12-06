# Değişiklik günlüğü

Bu projedeki tüm önemli değişiklikler bu dosyada tutulur.

Biçim [Keep a Changelog](https://keepachangelog.com/tr/1.1.0/) kurallarına, sürümleme
[Anlamsal Sürümleme](https://semver.org/lang/tr/) kurallarına uyar.

## [Yayınlanmamış]

## [0.1.0] - 2026-12-06

İlk sürüm. Birincil hedef Intel Arc A750 (DG2, `i915` sürücüsü).

### Eklendi

- **Canlı TUI** (ratatui) — üç görünüm: **Özet**, **Grafikler**, **Süreçler**; `1-3` veya `Tab` ile geçilir.
  - Özet: frekans, güç, sıcaklık ve VRAM stat kartları (sparkline'lı), 5 motorun doluluk çubukları,
    en çok GPU kullanan süreçler ve "Etkinlik" paneli.
  - Grafikler: frekans, güç, sıcaklık ve en yoğun motor için birimli eksenler, zaman etiketleri,
    min / ortalama / maks; `g` ile 60 sn ve 5 dk geçmişi arasında geçiş.
  - Süreçler: PID'e bağlı seçim, sıralama (`s`), filtre (`/`), kaydırma çubuğu, GPU mini çubuğu,
    dar terminallerde duyarlı sütunlar.
  - `F1` ile modal yardım ekranı: kısayollar ve okunamayan metriklerin nedenleri.
  - Truecolor, 256 renk ve `NO_COLOR` desteği; panik durumunda bile terminal geri yüklenir.
- **Metrikler:** GT frekansı (act / cur / min / max / boost), güç (W) ve güç limiti, sıcaklık, fan (RPM),
  voltaj (mV), VRAM kullanımı; render / copy / video / video-enhance / compute motor doluluğu.
- **Süreç bazlı kullanım:** `/proc/<pid>/fdinfo` üzerinden süreç başına motor doluluğu ve VRAM.
  Fork ile paylaşılan DRM istemcileri `(drm-pdev, drm-client-id)` anahtarıyla bir kez sayılır;
  tarama önbelleği sayesinde canlı sistemde tarama süresi yaklaşık 2 ms.
- **Komut satırı:** `--interval <ms>` (250–5000), `--card <N>`, `--once` (metin çıktısı),
  `--once --json` (script dostu JSON), `--record <dosya>` (TUI açıkken CSV'ye kayıt).
- `--record` mevcut bir CSV dosyasına ekleme yapar; her oturum kendi `session_start` değeriyle ayrılır.
  Eski biçimli (`session_start` sütunu olmayan) dosyaya eski biçimde eklenir ve uyarı verilir,
  tanınmayan dosya reddedilir.
- Okunamayan her metrik "—" olarak gösterilir; nedeni yardım ekranında ve JSON'daki `unavailable`
  alanında yazar.
- Salt okunur ve rootsuz çalışma: sysfs'e hiçbir şey yazılmaz.
- Donanımsız test altyapısı: `SysFs` soyutlaması ve gerçek A750'den alınmış fixture'lar;
  176 test, insta snapshot testleri dahil.
- Paketleme ve yayın: GitHub Actions CI (`fmt`, `clippy`, `test`, `--locked`), tag ile tetiklenen
  release iş akışı (x86_64 Linux tarball + sha256), AUR için `arctop` ve `arctop-git` PKGBUILD'leri.
- MIT veya Apache-2.0 çift lisans (`LICENSE`, `LICENSE-MIT`, `LICENSE-APACHE`).

### Bilinen sınırlamalar

- `i915`'te VRAM toplamı sysfs'de yok; kullanım gösterilir, toplam "—" olur.
- PMU henüz kullanılmıyor; motor doluluğu ve süreç verisi fdinfo'dan alınır.
- `xe` sürücüsü yolları henüz gerçek donanımda doğrulanmadı (bkz. `docs/DECISIONS.md` ADR-007).
- Tek GPU gösterilir; TUI içinde kart değiştirme yok, birden fazla kart için `--card` kullanılır.

[Yayınlanmamış]: https://github.com/Shidori5417/arctop/compare/v0.1.0...HEAD
[0.1.0]: https://github.com/Shidori5417/arctop/releases/tag/v0.1.0
