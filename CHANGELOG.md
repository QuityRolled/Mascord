# Changelog

Tüm önemli değişiklikler bu dosyada tutulur. Biçim: [Keep a Changelog](https://keepachangelog.com/tr/1.1.0/),
sürümleme: [Semantic Versioning](https://semver.org/lang/tr/).

Release notları, Actions'taki `release.yml` tarafından bu dosyadaki ilgili bölümden üretilir.
Bölüm başlığı `## [X.Y.Z]` biçiminde olmalı.

## [Unreleased]

## [0.1.0] - 2026-12-02

İlk Windows sürümü. Legcord (Electron) çekirdeği yerine Tauri v2 + Rust kabuğu.

### Added

- Tauri v2 tabanlı Mascord kabuğu: `discord.com/app` adresini WebView2'de açan ana pencere.
- Discord sayfasına `initialization_script` ile enjekte edilen `window.Mascord` köprüsü
  (`mascord_app_info`, `mascord_get_settings`, `mascord_set_settings`, `mascord_show_window`,
  `mascord_quit`).
- Rust tarafında sistem tepsisi: sol tık pencereyi açar, menüde "Mascord'u aç" / "Çıkış".
- `%APPDATA%\app.mascord.desktop\settings.json` üzerinde kalıcı ayarlar
  (`close_to_tray`, `start_minimized`, `tray_enabled`).
- `capabilities/discord-remote.json`: yalnızca `discord.com` origin'ine, yalnızca Mascord
  komutlarına IPC izni (fs/shell kapalı).
- Windows NSIS kurulum dosyası üreten GitHub Actions release hattı + Windows CI (fmt/clippy).
- Yeni Mascord logosu (`branding/mascord.svg`) ve `tauri icon` ile üretilen ikon seti.

### Changed

- Marka kimliği Legcord'dan Mascord'a taşındı: paket/uygulama adı, tanımlayıcı
  (`app.mascord.desktop`), ikonlar, README.
- Sürüm notu kaynağı `CHANGELOG.md` oldu; eski release'ler korunur.

### Removed

- Legcord'un Electron uygulaması (`src/`, `electron-builder.ts`, pnpm/rolldown yapılandırması,
  Electron paketleme iş akışları, flatpak/winget/docker dosyaları). Kaynak kod git geçmişinde
  durmaya devam ediyor.
- Electron'a özgü `legcord://` protokolü, `src/updater.ts` ve Legcord markalı dil dosyaları;
  bunların Tauri karşılıkları sırayla eklenecek.
