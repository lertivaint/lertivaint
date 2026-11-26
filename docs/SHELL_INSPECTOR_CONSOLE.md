# Kabuk Web Inspector — konsol hataları ve faz planı

Kabuk **ana pencere** Inspector’ı açın (menü veya geliştirici yüzeyi). **zsh** veya Terminal konsolu `shell_build_identity` çalıştırmaz.

## Hata envanteri

| # | Konsol mesajı | Kök neden | Faz | Durum (main) |
|---|----------------|-----------|-----|--------------|
| A | `Origin tauri://localhost is not allowed by Access-Control-Allow-Origin` + `manifest.json` | `checkVitrinUpdate` WebView içinden `fetch(lertivault.xyz)` | **Faz 1** | ✅ `vitrin_latest_release_version` (Rust/ureq IPC) |
| B | `checkVitrinUpdate – TypeError` (aynı CORS) | A ile aynı | **Faz 1** | ✅ |
| C | CSP `about:srcdoc` — stylesheet / script refused | NTP `frame.srcdoc` + satır içi CSS/JS | **Faz 2** | ✅ `start.html` URL + harici `ntp-start-page.css` / `ntp-start.js` |
| D | Eski gömülü UI (`checkVitrinUpdate` satır ~**5208** + `fetch manifest`) | Pack ikilisinin **mtime**'ı kaynaktan yeni → `apply-local-build` rebuild atladı; binary içinde hâlâ eski `main.js` | **Faz 0** | `strings` probe + `LERTIVAINT_APPLY_REBUILD=1` |
| E | `shell_build_identity` alanları eksik / şerit Premium | Eski `explorer-desktop` ikilisi | **Faz 0** | `apply-local-build` auto-rebuild + `quick-strings` |

## Faz 0 — Operasyon (Mac, her yeni `git pull` sonrası)

`#` ile aynı satırda `git pull` kullanmayın; yorum bazen yanlış yorumlanır.

```bash
cd ~/lertivaint
git pull origin main
bash scripts/mac-explorer-apply-local-build.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-quick-strings.sh "/Applications/Lertivaint Explorer.app"
```

`quick-strings` satırı **vitrin IPC: OK** göstermeli. Değilse:

```bash
LERTIVAINT_APPLY_REBUILD=1 bash scripts/mac-explorer-apply-local-build.sh
```

veya:

```bash
cargo build --release -p explorer-desktop
cp target/release/explorer-desktop "pack/Lertivaint Explorer.app/Contents/MacOS/explorer-desktop"
bash scripts/mac-explorer-apply-local-build.sh
```

**Teşhis:** Konsolda `main.js:5208` + `manifest.json` CORS görüyorsanız, güncel repoda 5208. satır `syncProductVersionLabels` — yani çalışan ikili **#1298 öncesi** gömülü UI.

Doğrulama (Inspector):

```js
await window.__TAURI__.core.invoke('shell_build_identity')
```

Beklenen alanlar: `release_channel`, `product_channel_label`, `macos_codesign_kind`, `unsigned_daily_driver`.

## Faz 1 — Vitrin güncelleme (CORS)

- **Değişmez:** `lertivault.xyz` tarafında CORS eklemek zorunlu değil; kabuk HTTP’yi Rust’ta yapar.
- **Dosyalar:** `lib.rs` (`vitrin_latest_release_version`), `main.js` (`checkVitrinUpdate` → `invoke`).

## Faz 2 — NTP / iframe CSP

- NTP: `#content` iframe → `tauri://localhost/start.html` (srcdoc yok).
- Satır içi stil/script → `ntp-start-page.css`, `ntp-start.js`.
- `tauri.conf.json`: `style-src 'self' 'unsafe-inline' https:`.

## Faz 3 — Gürültü azaltma (isteğe bağlı)

- Güncelleme şeridi gizli kaldığında `checkVitrinUpdate` hata logu bastırılmış (`catch` → banner gizle).
- Geliştirici yüzeyinde vitrin banner zaten opsiyonel.

## Faz 4 — Sunucu (düşük öncelik)

`Access-Control-Allow-Origin` yalnızca harici siteden tarayıcıda vitrin testi için gerekir; **Explorer kabuğu Faz 1 sonrası bu yolu kullanmaz.**