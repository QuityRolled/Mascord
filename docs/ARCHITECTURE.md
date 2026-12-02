# Mascord mimarisi

## Yaklaşım

Legcord'un yaklaşımı: Chromium'u (Electron) göm, `discord.com`'u yükle, preload ile JS enjekte et.
Mascord aynı fikri OS webview'i ile yapar:

| Katman | Legcord (Electron) | Mascord (Tauri) |
| --- | --- | --- |
| Render motoru | Gömülü Chromium | Windows'ta **WebView2** (Edge/Chromium tabanlı) |
| Kabuk dili | Node.js / TypeScript | **Rust** |
| Sayfa enjeksiyonu | `preload` script'leri | `WebviewWindowBuilder::initialization_script` |
| Pencere/tray/bildirim | Electron `BrowserWindow`, `Tray` | `tauri::WebviewWindowBuilder`, `tauri::tray` |
| Sayfa ↔ kabuk köprüsü | `contextBridge` / `ipcMain` | Tauri IPC (`invoke`) + ACL capability |
| Ayarlar | `config.json` (electron-store benzeri) | `settings.json` (`app_config_dir`) |
| Paketleme | electron-builder | `tauri build` (NSIS) |
| Özel protokol | `legcord://` (privileged scheme) | `mascord://` (henüz yok, yol haritasında) |
| Güncelleme | electron-updater | `tauri-plugin-updater` (yol haritasında) |

## Akış

1. `src-tauri/src/lib.rs` uygulamayı başlatır, `config::init` ayarları okur.
2. `tray::create` sistem tepsisi ikonunu ve menüsünü kurar.
3. `create_main_window` bir `WebviewWindow` açar: `WebviewUrl::External("https://discord.com/app")`
   ve `initialization_script(injection::BOOTSTRAP)`.
4. Bootstrap (`src-tauri/injected/mascord.js`) Discord'un kendi script'lerinden **önce** çalışır,
   `window.Mascord` nesnesini tanımlar. DOM hazır olduğunda `<html>`'e `mascord` sınıfını ekler.
5. Discord arayüzü `window.Mascord.invoke(...)` ile `mascord_*` komutlarını çağırır.
6. Pencere kapatma isteği: `close_to_tray` açıksa kapatma engellenir, pencere gizlenir.

## IPC güvenliği

`src-tauri/capabilities/discord-remote.json` sadece şunları açar:

```json
{ "windows": ["main"], "remote": { "urls": ["https://discord.com/*", "https://*.discord.com/*"] }, "local": false }
```

- Discord origin'ine yalnızca uygulamanın kendi (`mascord_*`) komutları açıktır; `fs`, `shell`,
  `http` gibi eklenti izinleri **verilmez**.
- `mascord_set_settings` yalnızca bilinen üç alanı yazar (`serde` alanları), dosya yolu
  kullanıcıdan gelmez.
- Yerel sayfa (`src-tauri/ui/index.html`) ayrı `local` capability'si kullanır.

## Rebrand haritası (Legcord → Mascord)

| Yer | Legcord'da | Mascord'da |
| --- | --- | --- |
| Uygulama adı / paket | `legcord`, `Legcord` | `mascord`, `Mascord` |
| Bundle kimliği | `app.legcord.Legcord` | `app.mascord.desktop` |
| Protokol | `legcord://` | `mascord://` (yol haritası) |
| Güncelleme kaynağı | `Legcord/Legcord` release'leri | `QuityRolled/Mascord` release'leri |
| İkonlar | Legcord logosu | `branding/` + `src-tauri/icons/` |
| Tray metinleri | İngilizce/Legcord | Türkçe/Mascord |
| Lisans dosyası | `license.txt` (OSL-3.0) | **aynı dosya, aynı telif** |

## Bilinen sınırlar (v0.1.0)

- Yalnızca Windows x64; NSIS çıktısı imzasız (SmartScreen uyarısı normaldir).
- Discord'un ses/ekran paylaşımı WebView2 üzerinde test edilmedi; Linux/macOS'ta ayrıca
  WebKitGTK kısıtları devreye girer.
- Rich Presence ve deep link henüz yok; RPC için kendi Discord uygulama ID'miz gerekiyor
  (Legcord'un ID'si kullanılamaz).
- Otomatik güncelleme yok; imzalama anahtarı (`TAURI_SIGNING_PRIVATE_KEY`) eklenince açılacak.
