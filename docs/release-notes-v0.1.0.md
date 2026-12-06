# arctop v0.1.0

Intel Arc GPU'lar için terminal tabanlı canlı izleme aracının ilk sürümü. Rust ve ratatui ile yazıldı, root gerektirmez. Birincil hedef Arc A750 (`i915`).

## Neler var

- **Canlı TUI:** Özet, Grafikler ve Süreçler görünümleri; `F1` ile yardım, `1-3` / `Tab` ile geçiş.
- **Sensörler:** frekans, güç (W) ve limit, sıcaklık, fan, voltaj, VRAM kullanımı.
- **Motor doluluğu:** render / copy / video / video-enhance / compute.
- **Süreç bazlı kullanım:** süreç başına GPU ve VRAM (fdinfo); sıralama, filtre, seçim.
- **Grafikler:** 60 sn ve 5 dk geçmiş, birimli eksenler, min / ort / maks.
- **Script desteği:** `--once`, `--once --json` ve `--record out.csv` (mevcut dosyaya oturum oturum ekler).
- **Açıklayıcı eksik veri:** okunamayan metrik "—" görünür, nedeni yardım ekranında yazar.
- **Renk:** truecolor, 256 renk ve `NO_COLOR`.
- Salt okunur; sysfs'e hiçbir şey yazmaz.

## Kurulum

Cargo ile:

```bash
cargo install --git https://github.com/Shidori5417/arctop --tag v0.1.0 arctop
```

Arch Linux (AUR):

```bash
yay -S arctop        # kararlı sürüm
yay -S arctop-git    # geliştirme sürümü
```

Hazır binary: bu sürümün Assets bölümünden `arctop-v0.1.0-x86_64-linux.tar.gz` indirilip `sha256` dosyasıyla doğrulanabilir.

**Gereksinimler:** Linux 6.x/7.x (CachyOS Linux 7.3 üzerinde test edildi; asgari çekirdek sürümü doğrulanmadı), `i915` veya `xe` sürücülü Intel Arc kart.

## Bilinen sınırlamalar

- `i915`'te VRAM toplamı sysfs'de yok; toplam "—" görünür.
- PMU kullanılmıyor; motor ve süreç verisi fdinfo'dan gelir.
- `xe` sürücüsü yolları gerçek donanımda henüz doğrulanmadı.
- TUI içinde kart değiştirme yok; birden fazla kart için `--card N` kullanın.

Tüm değişiklikler: [CHANGELOG.md](../CHANGELOG.md)
