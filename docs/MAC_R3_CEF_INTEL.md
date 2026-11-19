# R3 — macOS (Big Sur Intel) gerçek CEF motoru

**Hedef:** Explorer içinde gerçek `https://` sayfaları (CEF + explorer-renderer), yeni sekme hâlâ yerel dashboard.

## Tek komut (önerilen)

```bash
cd ~/lertivaint
export LERTIVAULT_SSH=root@37.230.105.99
export LERTIVAULT_PORT=23422
export LERTIVAULT_SSH_IDENTITY="$HOME/.ssh/id_ed25519"
./scripts/mac-vitrin-publish-cef-auto.sh
```

(`main` sync + `verify-r3-cef-ready` + `mac-r3-cef-pipeline` — adım adım isterseniz yalnızca `./scripts/mac-r3-cef-pipeline.sh`.)

İlk seferde CEF ~300–400 MB indirilir (`third_party/cef/`, git’e girmez). İndirme `scripts/resolve-cef-macos-download.mjs` ile Spotify **index.json** üzerinden çözülür (eski `131.3.5…` pin CDN'de yok — 404). **CEF ≥132:** C API başlıkları `include/capi/*_capi.h` altında; OSR shim `native/cef_osr_shim/lertiva_cef_capi.h` ile uyumludur (`verify-cef-capi-headers.mjs`).

## Gereksinimler

Ön kontrol:

```bash
./scripts/mac-r3-deps-check.sh
```

| Araç | Kurulum (Big Sur) |
|------|-------------------|
| **Xcode CLT** | `xcode-select --install` |
| **CMake** | `brew install cmake` (Homebrew: https://brew.sh) |
| **Rust** | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh` |
| **Node** | zaten var (v22+) |

Disk: ~2 GB boş (CEF + target).

**Sık hatalar**

| Hata | Çözüm |
|------|--------|
| `cmake: command not found` | `brew install cmake` **veya** CMake .dmg + `PATH` (aşağı) |
| `brew install` **already locked** | Önceki kurulum hâlâ çalışıyor; bitene kadar bekleyin, sonra `brew install cmake` tekrar |
| `LERTIVAINT_CEF_ROOT` = ssh key | **Yanlış.** `unset LERTIVAINT_CEF_ROOT` — CEF `third_party/cef`’e iner |

CMake .dmg: indirin → **Applications’a sürükleyin** → sonra PATH. Kurmadan sadece `export PATH=...` işe yaramaz.

```bash
ls /Applications/CMake.app/Contents/bin/cmake   # dosya olmalı
export PATH="/Applications/CMake.app/Contents/bin:$PATH"
cmake --version
```

Teşhis: `./scripts/mac-cmake-status.sh`

Deploy değişkenleri (CEF ile karıştırmayın):

```bash
export LERTIVAULT_SSH=root@37.230.105.99
export LERTIVAULT_PORT=23422
export LERTIVAULT_SSH_IDENTITY="$HOME/.ssh/id_ed25519"
```

## Adım adım

| # | Komut | Ne olur |
|---|--------|---------|
| 1 | `bash scripts/download-cef-macos.sh` | Spotify CEF Standard, `macosx64` veya `macosarm64` |
| 2 | `node scripts/build-cef-osr-shim.mjs` | `liblertiva_cef_osr.dylib` + helper |
| 3 | `cargo build --release -p explorer-renderer --features cef-embed` | Motor süreci |
| 4 | `bash scripts/stage-macos-cef-for-bundle.sh` | `dist/macos-beta-cef-resources`, manifest `staged: true` |
| 5 | `bash scripts/package-macos-unsigned-dmg.sh` | `.app` içine `Resources/macos-beta-cef-resources` kopyalanır |
| 6 | `./scripts/publish-vitrin-macos-unsigned.sh` | vitrin + dmg |

Tauri derlemesi yalnızca `cef-bundle-manifest.json` gömer (tüm CEF framework'ü değil); tam CEF gömme `package-macos-unsigned-dmg.sh` rsync ile yapılır — aksi halde `cargo build` sırasında `Permission denied (os error 13)` görülebilir.

`ship-027` derleme hatası sonrası kurulum: `bash scripts/mac-explorer-apply-from-dmg.sh` (önceki R3 dmg).

**R3 pipeline sonrası sıra (Mac):**

1. `bash scripts/mac-explorer-apply-local-build.sh` (R3 artık bunu otomatik de çağırır)
2. `bash scripts/mac-explorer-verify-cef-installed.sh`
3. Explorer aç → **omnibox** `https://example.com` (NTP ortası vitrin araması değil)
4. `bash scripts/mac-explorer-launch-trace.sh` — `+` → `[explorer-trace] new_tab`

## Başarı işaretleri

- Build log: `[macos-cef-stage] staged →` (placeholder değil)
- `[macos-dmg] embedded CEF stage`
- Uygulama: kırmızı motor banner **yok**; omnibox’tan `https://example.com` içerik gelir (iframe değil OSR)
- Ayarlar / motor: `CEF hazır` (start sayfası badge)

## Sorun giderme

| Belirti | Çözüm |
|---------|--------|
| `framework not found` | `ls third_party/cef/Release/` — Framework var mı? `download-cef-macos.sh` tekrar |
| Shim build fail | `xcode-select --install`, CMake |
| Hâlâ beyaz kutu | Eski dmg; `mac-r3-cef-pipeline` ile yeni dmg kur |
| `Broken pipe` / `nav-error-renderer` | `bash scripts/mac-explorer-cef-navigate-diagnose.sh` → `summary.txt` (crash / `browser_created timeout` / CEF `debug.log`); sonra `mac-vitrin-publish-cef-auto.sh` |
| Smoke `browser_created` sonra hemen `rc=1`, `on_paint` yok | OSR **GetViewRect** eksikliği (smoke **v23**); `git pull` + yeniden `mac-vitrin-publish-cef-auto.sh` — stderr’de `loading_state` / `load_error` satırları da görünür |
| `cef_initialize failed` / smoke `v14` | Fix dalı: `bash scripts/mac-checkout-cef-init-fix.sh` (yorumlu `git checkout … #` satırını yapıştırmayın); smoke `v16` beklenir. `mac-vitrin-publish-cef-auto` artık `main` dışında main sync yapmaz. |
| `mach_port_rendezvous` / `parent died?` | CEF GPU/utility helper’lar `bootstrap_look_up …MachPortRendezvousServer` arar (Chromium paylaşımlı bellek ana süreçte kayıtlı değilse). Smoke’ta da görülebilir; `navigation_committed` + `osr_full_shm_path` yine gelir. Mitigation: `LERTIVAINT_CEF_ENABLE_GPU=0` iken `--disable-gpu` + `--in-process-gpu` (`lertiva-cef-shim`), `0.0.33-live-osr-pump` ile mesaj döngüsü pump. Teşhis: `bash scripts/mac-explorer-live-osr-probe.sh`, canlı: `shell_active_osr_shm_probe` (blank_ratio>0.92 → ilk kare siyah, paint_tick beklenir). |
| Omnibox Google ama NTP / kum saati / tepki yok | Şerit `0.0.33-paint-tick-guard`: arka plan navigate + paint_tick yalnızca canlı renderer oturumu / `render_meta` ile. `unknown tab_id` / `cef_initialize failed` döngüsü → pull + republish |
| Vitrin banner / Google’da NTP kalıyor | **`mac-vitrin-publish-auto.sh` DMG’si CEF gömmez** — `cef_runtime_ready=false`, WebKit iframe. Gerçek motor: **`bash scripts/mac-vitrin-publish-cef-auto.sh`**. UI `0.0.33-cef-engine-gate`: CEF yokken harici URL’de ara sayfa + `shell_open_external_url` (Motor rehberi). |
| Smoke/probe OK, canlıda siyah | **`0.0.33-osr-input-live`+**: OSR + **`lertiva_cef_osr_send_input`**. `explorer-osr-last-nav.json`. **`bash scripts/mac-explorer-full-terminal-diagnose.sh`**. |
| Gatekeeper | İmzasız: Sağ tık → Aç |

Plan: [REAL_COMPETITOR_MASTER_WAVES.md](REAL_COMPETITOR_MASTER_WAVES.md) dalga **R3**.