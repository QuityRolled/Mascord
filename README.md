# Mascord

Hafif, **Tauri + Rust** tabanlı Discord istemcisi. `discord.com`'u işletim sisteminin kendi
webview'inde açar, kabuğu (pencere, tray, ayarlar, otomatik güncelleme) Rust tarafında yürütür.

Mascord, [Legcord](https://github.com/Legcord/Legcord) projesinin tasarımından ve davranışından
türetilmiş bir çalışmadır; Electron yerine Tauri kullanır. Legcord'un tüm git geçmişi bu depoda
korunur (`git log`).

- Durum: **v0.1.0 — yalnızca Windows x64**
- İndirme: [Releases](https://github.com/QuityRolled/Mascord/releases)
- Lisans: OSL-3.0 (bkz. `license.txt`)

## Neler var

- `discord.com`'u açan tek pencere (Windows: WebView2)
- Rust tarafında sistem tepsisi (tray) + tray menüsü
- Ayarlar: kapatınca tray'de kal, tray'de başla, tray'i kapat (`settings.json`)
- Discord sayfasına sayfa yüklenmeden enjekte edilen `window.Mascord` köprüsü
- GitHub Actions ile Windows NSIS kurulum dosyası üreten release hattı

Arayüz tarafı hâlâ discord.com'dur; bu bir "native yeniden yazım" değil, native **kabuk**
yaklaşımıdır (Legcord'un yaklaşımının Rust/Tauri karşılığı).

## Yol haritası

- [ ] Mascord ayar ekranı (enjekte edilen arayüz)
- [ ] Otomatik güncelleme (`tauri-plugin-updater`, imzalı build)
- [ ] `mascord://` deep link protokolü + tek örnek (single instance)
- [ ] Rich Presence (kendi Discord uygulama ID'miz)
- [ ] macOS / Linux hedefleri

## Geliştirme

Gereksinimler (Windows):

- Rust (stable) + Visual Studio Build Tools (C++ masaüstü iş yükü)
- WebView2 Runtime (Windows 10/11'de hazır)
- `npm install --global @tauri-apps/cli@^2`

```powershell
# ikonlar depoda tutulmaz, vektör kaynaktan üretilir (bir kez / logo değişince)
tauri icon branding/mascord.svg -o src-tauri/icons

tauri dev     # geliştirme
tauri build --bundles nsis   # Windows kurulum dosyası -> src-tauri/target/release/bundle/nsis/
```

Logo kaynağı `branding/mascord.svg` (vektör). `src-tauri/icons/` üretilen çıktıdır ve git'e girmez;
CI, derlemeden önce aynı komutla üretir.

Enjekte edilen script `src-tauri/injected/mascord.js` içinde; derleme adımı yok, Rust
`include_str!` ile gömer — değiştirince sadece yeniden derlemek yeterli.

Mimari ve güvenlik modeli: [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md)

## Release ve commit düzeni

- Her mantıksal değişiklik ayrı commit (conventional commits: `feat:`, `fix:`, `ci:` …).
- Her sürüm `vX.Y.Z` etiketiyle yayınlanır; sürüm notları `CHANGELOG.md`'deki ilgili
  bölümden üretilir.
- **Eski release'ler silinmez**, etiketler yeniden yazılmaz — sürüm geçmişi GitHub Releases
  sayfasında birikir.

## Atıf ve lisans

Mascord, Legcord projesinden türetilmiştir. Legcord, Open Software License 3.0 ile
lisanslanmıştır; `license.txt` dosyası olduğu gibi korunur ve telif bildirimleri muhafaza
edilir. Legcord adı yalnızca bu atıf bağlamında geçer; Mascord adı, ikonları, ürün kimliği ve
`mascord://` protokolü bu projeye aittir.

## Yasal uyarı

Mascord, Discord Inc. ile bağlantılı değildir. Üçüncü parti istemciler Discord'un kullanım
koşulları kapsamında resmî olarak desteklenmez; hesabınızla ilgili riski kabul ederek
kullanın.
