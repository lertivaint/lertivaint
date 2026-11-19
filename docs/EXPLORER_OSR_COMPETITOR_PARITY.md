# Explorer OSR — rakip parite planı (fazlı)

Referans: macOS Chrome/Safari (GPU compositor, ~60 Hz, çok süreç CEF).

Güncel taban: **0.0.43-osr-competitor-parity** (`main`). Her faz: dal `cursor/explorer-osr-parity-fazN-*-7ba5` → PR → `main` → yerel `mac-vitrin-publish-cef-auto.sh` (Actions zorunlu değil).

| Madde | ~Parite (0.0.43) | Hedef |
|-------|------------------|-------|
| 1. Çözünürlük zinciri (view ↔ SHM ↔ canvas) | ~82% | ~95% (Faz 3–4) |
| 2. DPR + paint tick (DMG) | ~68% | ~90% (Faz 2) |
| 3. Son kare + loading overlay | ~85% | ~92% (Faz 2) |
| 4. CEF paket + helper smoke | ~50% kapı / ~75% canlı | ~95% (Faz 1) |

## Faz 1 — Smoke + publish kapısı (`0.0.44-osr-smoke-live-helpers`)

**Hedef:** `mac-explorer-bundled-renderer-smoke.sh` yanlış `helper_count=0` ile `mac-r3` publish’i kırmasın; IPC + canlı helper havuzu ile doğrula.

- Renderer.app ile uzun ömürlü IPC (paint_tick tekrarları, helper poll penceresi).
- `helper_count=0` iken çalışan Explorer’daki Helper süreçleri kabul (`LERTIVAINT_SMOKE_ACCEPT_LIVE_HELPERS=1` varsayılan).
- UYARI: `osr_preview_width ≤200` + geniş `frame_width` — metadata; kabuk SHM kullanır.

**Doğrulama:** `bash scripts/mac-explorer-bundled-renderer-smoke.sh "/Applications/Lertivaint Explorer.app"`

## Faz 2 — Akıcılık (`0.0.45-osr-fluidity-paint-burst`)

**Hedef:** Yenileme / scroll rakibe yakın his (~85% madde 2–3).

- F5 / `refresh_tab`: rAF veya 16–32 ms `invokeOsrPaintTick` burst.
- `wheel` sonrası 60 Hz’e kadar paint tick (mevcut dedupe ile).
- Canlı döngü: aktif sekme ~250–500 ms, nav’da 60–120 ms.

## Faz 3 — Gözlemlenebilir zincir (`0.0.46-osr-chain-hud`)

**Hedef:** Madde 1 teşhisi; 1:1 CSS sapması ayıklanır (~95% netlik).

- Dev panel / diagnose: `frame`, SHM boyutu, `device_scale`, `oneToOne`, son tick ms.
- Opsiyonel: smoke’ta `osr_full_shm_path` assert (kurulu .app).

## Faz 4 — Metal / GPU texture (`0.0.47+`, uzun)

**Hedef:** CPU `putImageData` yerine texture; madde 1–2 ~95%+.

- Tauri OSR texture / wgpu yolu (mevcut ROADMAP Faz 4+ ile hizalı).
- Bu faz ayrı PR yığını; önce Faz 1–3 günlük sürücü.

## Merge + deploy (Mac)

```bash
git pull origin main
./scripts/mac-vitrin-publish-cef-auto.sh   # Faz 1 sonrası smoke yeşil
```

Şerit dalga sabiti: `EXPLORER_SHELL_FIX_WAVE` / `main.js?v=` (Faz 2+ kabuk değişince güncellenir).