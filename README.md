# NotchScore

**NotchScore**, tamamen **Rust** ile geliştirilmiş; canlı spor skorlarını ekranın üst-ortasında modern, minimal **Dynamic Island / Notch** formunda ve **Frosted Glass (Buzlu Cam)** temasıyla gösteren açık kaynaklı ve ücretsiz masaüstü uygulamasıdır.

Windows ve macOS (Apple Silicon & Intel) üzerinde yerel (native) olarak çalışır.

## Öne Çıkan Özellikler

- **%100 Saf Rust**: `eframe` / `egui` + `ureq` (`rustls`) + `tray-icon` — Electron, Node.js veya harici runtime gerektirmez.
- **Adaptif Frosted Glass Tema**: Koyu Glass (Obsidian) ve Açık Glass (Pearl) arasında yumuşak renk geçişi, ayarlanabilir cam opaklığı, üst speküler cam parlaklığı ve gol/skor değişimlerinde dinamik aura efekti.
- **Dynamic Island Etkileşimi**: Yay fiziği (spring physics) ile kompakt notch kapsülünden genişletilmiş Glass kartına akıcı dönüşüm. Üzerine gelince veya tıklayınca açılır, sabitlenebilir.
- **Çoklu Spor Desteği (Ücretsiz & API Anahtarsız)**:
  - **Futbol**: Trendyol Süper Lig, UEFA Champions League, Premier League, LaLiga, Bundesliga, Serie A
  - **Basketbol**: NBA, EuroLeague
  - **Formula 1**: Canlı yarış/sıralama liderlik tablosu ve tur bilgisi
  - **Tenis**: ATP & WTA canlı set/oyun skorları
- **Dahili Demo Simülasyon Modu**: Çevrimdışı olduğunuzda veya canlı maç yokken notch arayüzünü ve skor animasyonlarını anında deneyimleyebilirsiniz.
- **Sistem Tepsisi / Menü Çubuğu**: Windows sistem tepsisi ve macOS menü çubuğundan hızlı gizle/göster, tema değiştirme, yenileme ve çıkış.
- **Kalıcı Ayarlar**: Seçilen tema, cam opaklığı, favori maçlar, üst boşluk ve spor filtreleri otomatik olarak yerel yapılandırma dosyasına kaydedilir.

## Kurulum ve Çalıştırma

### Gereksinimler
- [Rust](https://rustup.rs/) (stable toolchain)

### Windows & macOS
```bash
git clone https://github.com/berksemerci/notch-score.git
cd notch-score
cargo run --release
```

### Testleri Çalıştırma
```bash
cargo test
```

## Proje Mimarisi

```text
src/
├── main.rs            # Şeffaf, çerçevesiz, her zaman üstte pencere başlatıcı (Windows & macOS)
├── app.rs             # Dynamic Island durum makinesi, yay animasyonları ve pencere konumlandırma
├── config.rs          # JSON ayar kalıcılığı
├── platform.rs        # Windows (Win32) & macOS (CoreGraphics Retina) ekran genişliği tespiti
├── tray.rs            # Prosedürel glass ikonlu sistem tepsisi / menü çubuğu
├── sports/
│   ├── model.rs       # Birleşik spor, lig ve maç veri modelleri
│   ├── espn.rs        # Ücretsiz, API anahtarsız ESPN canlı skor istemcisi
│   ├── demo.rs        # Canlı saat ve skor simülasyonu (Demo Modu)
│   └── poller.rs      # Arayüzü bloklamayan arka plan veri çekme iş parçacığı
└── ui/
    ├── spring.rs      # Sönümlü harmonik yay fiziği motoru
    ├── theme.rs       # Koyu/Açık Frosted Glass paleti ve katmanlı cam çizici
    ├── notch.rs       # Kompakt Dynamic Island kapsül görünümü
    └── drawer.rs      # Genişletilmiş Glass kartı, spor filtreleri, maç listesi ve ayarlar
```

## Lisans

Bu proje [MIT Lisansı](LICENSE) altında açık kaynaklı ve ücretsiz olarak sunulmaktadır.
