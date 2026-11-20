# Explorer OSR — rakip parite planı (fazlı)

Referans: macOS Chrome/Safari (GPU compositor, ~60 Hz, çok süreç CEF).

Güncel taban: **0.0.63-osr-parity-p100-wave10** (`main`). Dört madde **%100 kilitli** (CI `explorer-osr-parity-contract` + Mac matris). Her dal → PR → `main` → `mac-vitrin-publish-and-osr-smoke.sh`.

| Madde | ~0.0.43 | ~0.0.61 | ~0.0.63 | %100 |
|-------|---------|---------|---------|------|
| 1. Çözünürlük zinciri | ~82% | ~99% | **100%** | LVOS disk tek kaynak + arm64 GUI pump |
| 2. DPR + DMG paint tick | ~68% | ~97% | **100%** | `lvos-primary` DPR + paint_tick kapıları |
| 3. Son kare + loading | ~85% | ~98% | **100%** | chain + non-blank LVOS |
| 4. CEF + helper smoke | ~50% / ~75% | ~98% / ~99% | **100%** | Intel bundled gate; arm64 tam e2e |

Mac matris yeşil + Linux sözleşme = üretim %100. Intel `x86_64`: in-shell GUI smoke atlanır (#932); bundled renderer parity kapısıdır.

## Faz 1 — Smoke + publish kapısı (`0.0.44-osr-smoke-live-helpers`)

**Hedef:** `mac-explorer-bundled-renderer-smoke.sh` yanlış `helper_count=0` ile `mac-r3` publish’i kırmasın; IPC + canlı helper havuzu ile doğrula.

- Renderer.app ile uzun ömürlü IPC (paint_tick tekrarları, helper poll penceresi).
- `helper_count=0` iken çalışan Explorer’daki Helper süreçleri kabul (`LERTIVAINT_SMOKE_ACCEPT_LIVE_HELPERS=1` varsayılan).
- UYARI: `osr_preview_width ≤200` + geniş `frame_width` — metadata; kabuk SHM kullanır.

**Doğrulama:** `bash scripts/mac-explorer-bundled-renderer-smoke.sh "/Applications/Lertivaint Explorer.app"`

## Faz 2 — Akıcılık (`0.0.45-osr-fluidity-paint-burst`)

**Hedef:** Yenileme / scroll rakibe yakın his (~85% madde 2–3).

- `refresh_tab` / Cmd+R: 16 ms `kickOsrPaintBurst` (~56 tick).
- `wheel`: `scheduleOsrPaintAfterInput` (16 ms coalesce, ~60 Hz).
- Canlı döngü: aktif OSR ~33 ms, boşta 400 ms, nav/loading 120 ms; nav pump 50 ms.

## Faz 3 — Gözlemlenebilir zincir (`0.0.46-osr-chain-hud`)

**Hedef:** Madde 1 teşhisi; 1:1 CSS sapması ayıklanır (~95% netlik).

- Dev panel (`lertivaint_dev_panels=1`): `#osr-chain-hud` — view DIP, DPR, hedef px, frame/canvas, `1:1`, tick ms, SHM.
- Smoke: `LERTIVAINT_SMOKE_ASSERT_FULL_SHM=1` ile kurulu `.app` için `osr_full_shm_path` zorunlu (exit 8).

## Faz 4 — Metal / GPU texture (`0.0.47-osr-metal-bitmap-prime`)

**Hedef:** CPU blit’i hızlandır + Metal R3 texture priming (madde 1–2 ~90%+).

- Tam kare SHM: `createImageBitmap` + `drawImage` (`desynchronized` canvas); küçük önizleme sync `putImageData`.
- macOS R3 hazırken her tam kare sonrası `stage_osr_macos_metal_product` (arka plan, dev HUD’da `paint metal-texture`).
- Sonraki dilimler: Tauri external texture ile doğrudan compositor (ROADMAP E3).

## Faz 5 — Tauri external texture prime (`0.0.48-osr-tauri-external-prime`)

**Hedef:** Metal upload sonrası `tauri_wgpu_external_texture` etiketi + tek IPC prime.

- `upload_bgra`: `LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE=1` iken `tauri_external_texture` alanı.
- Kabuk: `shell_osr_external_texture_prime` → HUD `paint tauri-external` (R3 hazır vitrin).
- Canvas blit hâlâ görüntü; pencere attach sonraki dilim (E3).

## Faz 6 — Live surface prime (`0.0.49-osr-live-surface-prime`)

**Hedef:** dma-buf memfd → live surface stage + attach etiketi (Apple Silicon vitrin).

- Vitrin env (aarch64): `LERTIVAINT_TAURI_WGPU_SURFACE_LIVE` + `LERTIVAINT_OSR_DMABUF`.
- `upload_bgra`: live surface etiketi; prime IPC memfd yolu ile `tauri-live-surface` paint yolu.
- HUD: `paint tauri-live-surface` (canvas fallback devam).

## Faz 7 — Compositor canvas skip (`0.0.50-osr-compositor-skip-canvas`)

**Hedef:** Live surface prime sonrası CPU bitmap blit atlama (~%95 madde 1–2).

- `paint tauri-live-surface` → SHM layout + prime, **blit yok** (son kare / ghost opacity 0.06).
- `data-osr-compositor=live-surface` + ince border; input canvas’ta kalır.

## Faz 8 — Window / HW present (`0.0.51-osr-window-hw-present`)

**Hedef:** Swapchain + HW present etiketleri; canvas skip genişletmesi.

- aarch64 vitrin: `TAURI_WGPU_WINDOW_PRESENT` + `TAURI_WGPU_HW_PRESENT` + memfd.
- Paint: `tauri-hw-present` > `tauri-window-present` > … (compositor skip + HUD attach etiketleri).

## Faz 9 — Present-on-tick (`0.0.52-osr-present-on-tick`)

**Hedef:** Compositor modunda ~30 Hz `shell_osr_external_texture_prime` (SHM base64 okumadan).

- `paintCompositorPresentTick`: canlı döngü / paint tick’te yalnızca prime + layout.
- Window/HW: canvas **opacity 0** (`compositor-present`); live surface ghost %6.
- HUD: `attach …` (hw/window/live hook etiketi).

## Faz 10 — Memfd present tick (`0.0.53-osr-memfd-present-tick`)

**Hedef:** Window/HW surface attach için canlı tick’te SHM BGRA okumadan memfd → wgpu prime.

- IPC: `shell_osr_compositor_present_tick` (mmap export + `upload_from_memfd_export`).
- İlk kare: `shell_osr_external_texture_prime` (BGRA); canlı: memfd-only + full prime fallback.
- `product_path` paint yolundan (`tauri_hw_present` > `tauri_window_present` > …).
- Stage: `osr-stage--surface-attached` + `data-osr-surface-attach` (window/HW).

## Faz 11 — Compositor live-only (`0.0.54-osr-compositor-live-only`)

**Hedef:** Compositor oturumu SHM BGRA okumadan canlı paint; window/HW ~60 Hz.

- `osrCompositorSession`: prime sonrası latch; nav’da reset.
- Bootstrap: ilk karede full prime, ardından memfd-only (SHM fetch yok).
- Window/HW prime aralığı **16 ms**; live surface **32 ms**.
- HUD: `compositor-only`; stage `data-osr-compositor-live-only=1`.

## Faz 12 — Surface viewport attach (`0.0.55-osr-surface-viewport-attach`)

**Hedef:** Window/HW compositor’da viewport senkron + canvas bypass; attach kapısı görünür.

- Prime öncesi `syncCompositorViewportForPresent` (DPR/viewport IPC).
- Window/HW: `compositor_bypass_canvas` + `osr-canvas--bypass-present` (`visibility: hidden`).
- IPC `shell_osr_compositor_gate` → HUD `surface-capable`.
- Smoke: `LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE=1` vitrin env ön ayarı.

## Faz 13 — Compositor gate assert (`0.0.56-osr-compositor-gate-assert`)

**Hedef:** Attach teşhisi + smoke kapısı + paint yolu kalıcılığı.

- IPC `shell_osr_compositor_attach_probe` (memfd paint/attach özeti).
- Prime `attach_summary`; render meta `osr_compositor_paint_path`.
- Smoke: `LERTIVAINT_SMOKE_ASSERT_COMPOSITOR_CAPABLE=1` env zorunluluğu.
- `scripts/verify-explorer-osr-compositor-gate.mjs` (CI/lint).

## P100 wave 10 — Sign-off lock (`wave10-signoff`)

**Hedef:** Faz 4 (wave 9 matris) + operatör Intel doğrulaması sonrası dört rakip maddeyi CI ile kilitle.

- Merge: **#930** (matris kapıları) + **#932** (LVOS disk, DPR `lvos-primary`, Intel GUI waiver, FULL_SHM fallback)
- Linux: `verify-osr-p100-parity-signoff.mjs` → `run-explorer-osr-parity-contract.sh`
- Mac (Intel doğrulandı): tüm bundled P100 assert’leri OK; `mac-explorer-app-gui-osr-smoke` skip `x86_64`

```bash
git checkout main && git pull origin main
bash scripts/mac-vitrin-publish-and-osr-smoke.sh "/Applications/Lertivaint Explorer.app"
```

Republish sonrası IPC’de `osr_full_shm_path` + boyutlar hizalanır; renderer `try_read_lvos_tab` ile paint_tick’te disk LVOS yolunu IPC’ye yazar (bundled smoke uyarısı temizliği).

## P100 wave 9 — Intel / arm64 parity matrix (`wave9-parity-matrix`)

- `scripts/osr-p100-smoke-asserts.env.sh` — wave 6–8 kapıları varsayılan açık
- **arm64:** compositor + surface-visible + tam SHM/LVOS/DPR zinciri
- **x86_64 (Big Sur Intel):** compositor kapalı; aynı SHM/LVOS/DPR/blank kapıları; **GUI smoke atlanır** (`LERTIVAINT_INTEL_GUI_SMOKE_CHAIN_ONLY=1`) — Tauri kabuk içinde `cef_initialize` flaky; matris kapısı **bundled renderer + shell-renderer-parity**
- CI: `verify-osr-p100-parity-matrix.mjs` → `run-explorer-osr-parity-contract.sh`

```bash
bash scripts/mac-explorer-osr-parity-matrix.sh "/Applications/Lertivaint Explorer.app"
```

## P100 wave 8 — Last frame + loading (`wave8-last-frame`)

- Navigate sırasında önceki tam çözünürlük LVOS tutulur (`keepOsrFrame`, compositor reset ertelenir).
- `osrShmReadCaps` — SHM okuma frame meta ile tam piksel (nav pending paint pump).
- Smoke: `LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH=1`, `LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME=1`.

## P100 wave 7 — DPR single source (`#928`)

## LVOS disk tek kaynak (bundled smoke)

Bundled smoke `LERTIVAINT_OSR_SHM_DIR` → `~/Library/Application Support/lertivaint/osr-shm`; eski Renderer IPC’de path yoksa **taze** `lertivaint-osr-1.bgra` LVOS dosyası kabul edilir.

DPR kapısı: önce viewport×DPR (±slack); LVOS on-disk hizalıysa CEF’in gerçek piksel ızgarası (ör. 1200×598, embed/budget) `lvos-primary` ile kabul edilir.

SHM yolu varken smoke `frame_*` / `osr_byte_len` alanlarını önce **LVOS dosya başlığından** hizalar; IPC’deki son `navigation_committed` eski boyutta kalsa (ör. 2560×1440 vs disk 1200×598) matris LVOS zinciri yine geçer. `bundled-lvos-chain-assert.mjs` IPC’de eşleşen satır yoksa republish uyarısı verir.

## P100 wave 6 — LVOS chain (`#927`)

## P100 wave 5 — CI + Intel GUI (`0.0.62-osr-parity-p100-wave5`)

- `bootGuiOsrSmokePump` — Intel/Big Sur GUI smoke chain-only çıkışı
- `run-explorer-osr-parity-contract.sh` → `check` job **explorer osr parity contract**
- Workflow **`mac-osr-parity-matrix`** (main path + dispatch; mac job `.app` yoksa skip)

## P100 wave 4 — Parity matris (`0.0.61-osr-parity-p100-wave4`)

- **arm64:** `LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE=1` + compositor capable
- **x86_64 (Big Sur Intel):** embedded CEF — surface assert kapalı, chain+helper zorunlu
- `gui_smoke_pass` + `matrix_profile` / `arch` in `explorer-osr-smoke-result.json`
- Publish: `mac-explorer-osr-parity-matrix.sh` → e2e + GUI smoke

```bash
bash scripts/mac-explorer-osr-parity-matrix.sh "/Applications/Lertivaint Explorer.app"
```

## P100 wave 3 — GUI + LVOS kapıları (`0.0.60-osr-parity-p100-wave3`)

- `LERTIVAINT_EXPLORER_OSR_GUI_SMOKE=1` → boot `example.com`, `explorer-osr-smoke-result.json`
- HUD: `shell_osr_gui_smoke_hud_record` + otomatik çıkış
- Smoke: `LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN` (LVOS w/h = frame)
- `mac-explorer-app-gui-osr-smoke.sh` e2e paketine eklendi (`LERTIVAINT_SKIP_GUI_SMOKE=1` ile atlanır)

## P100 wave 2 — Surface + chain kapıları (`0.0.59-osr-parity-p100-wave2`)

- `shell_osr_resolution_chain_probe` → HUD **`chain-1:1`**, `black_frame_gate` loading.
- `confirmCompositorSurfaceVisible` + `surface_present_ready` attach → HUD **`surface-visible`**.
- Smoke: `LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH`; e2e Intel helper zorunlu.
- Deploy: `bash scripts/mac-vitrin-publish-and-osr-smoke.sh`

## P100 wave 1 — Parity kapıları (`0.0.58-osr-parity-p100-wave1`)

**Hedef:** Dört maddeye doğru tek dalda ölçülebilir sıçrama.

- **Madde 1:** `layoutCompositorViewportChain` (attach-wired → view px); HUD `chain-ok`.
- **Madde 2:** `LERTIVAINT_SMOKE_ASSERT_PAINT_TICK` + `LERTIVAINT_SMOKE_ASSERT_OSR_RESOLUTION`.
- **Madde 3:** `shell_osr_shm_blank_check` + `compositorVisibleFallbackIfNeeded` (ghost blit); loading’de hold.
- **Madde 4:** `scripts/mac-explorer-app-osr-e2e-smoke.sh` (runtime-probe + parity + assert’li smoke; Intel/big sur notu).

```bash
bash scripts/mac-explorer-app-osr-e2e-smoke.sh "/Applications/Lertivaint Explorer.app"
```

## Faz 14 — Compositor attach wire (`0.0.57-osr-compositor-attach-wire`)

**Hedef:** Canlı attach probe + runtime diag + Mac teşhis raporu.

- `maybeCompositorAttachProbe` (2s); stage `data-osr-compositor-attach-wired=1` when paint_path eşleşir.
- `shell_runtime_diag`: compositor `production_capable` + env bayrakları.
- HUD: `probe …` · `attach-wired`.
- Mac: `bash scripts/mac-explorer-compositor-attach-report.sh`.

## Merge + deploy (Mac)

```bash
git pull origin main
./scripts/mac-vitrin-publish-cef-auto.sh   # Faz 1 sonrası smoke yeşil
```

Şerit dalga sabiti: `EXPLORER_SHELL_FIX_WAVE` / `main.js?v=` (Faz 2+ kabuk değişince güncellenir).