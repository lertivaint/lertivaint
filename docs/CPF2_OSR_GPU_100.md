# CPF-2/3 OSR → GPU — günlük sürücü %100 planı

**Hedef:** C5 + P100 **sözleşme %100** mevcut; Chrome’a göre **hissedilen OSR zinciri %94–98** (Mac) + üç platform roster.

**Referans:** [EXPLORER_OSR_COMPETITOR_PARITY.md](EXPLORER_OSR_COMPETITOR_PARITY.md) · [PERFORMANCE_BUDGET.md](PERFORMANCE_BUDGET.md) · [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) CPF-2/3.

---

## Durum özeti

| Ölçek | Chrome’a göre | Kanıt |
|-------|---------------|--------|
| **Sözleşme (C5 + P100)** | **%100** | `verify-c5-osr-competitor.mjs`, `verify-osr-p100-parity-signoff.mjs` |
| **Hissedilen (CPF-2/3)** | **~88–92%** Intel · arm64 hedef **~94–98%** | Intel CPU-OSR saha ✓ (2025-11); resize/DPR/jank; Win/Linux saha |
| **Hedef** | **%94–98** his (Mac) | **CPF-2R-0…R-10** + **CPF-3R-* |

---

## CPF-2R dalga tablosu

| Dalga | Odak | Verify |
|-------|------|--------|
| **R-0** | P100 dört madde repo kilidi | `verify-cpf2-osr-100-r0.mjs` ✓ (repo) |
| **R-1** | Viewport IPC coalesce | `verify-cpf2-osr-100-r1.mjs` ✓ (repo) |
| **R-2** | Son kare + loading ghost (wave 8) | `mac-explorer-osr-resize-ghost-smoke.sh` + `verify-cpf2-osr-100-r2.mjs` ✓ (repo) |
| **R-3** | DPR stres (1x / 2x / lvos-primary) | `mac-explorer-osr-dpr-stress-smoke.sh` + `verify-cpf2-osr-100-r3.mjs` ✓ (repo) |
| **R-4** | Intel LVOS = görünen piksel | `mac-explorer-osr-intel-lvos-signoff-smoke.sh` + `verify-cpf2-osr-100-r4.mjs` ✓ (repo) |
| **R-5** | arm64 compositor zorunlu | `mac-explorer-osr-arm64-compositor-smoke.sh` + `verify-cpf2-osr-100-r5.mjs` ✓ (repo) |
| **R-6** | Çoklu sekme LVOS | `mac-explorer-osr-multi-tab-lvos-smoke.sh` + `verify-cpf2-osr-100-r6.mjs` ✓ (repo) |
| **R-7** | Windows OSR beta | `mac-explorer-osr-windows-beta-smoke.sh` + `verify-cpf2-osr-100-r7.mjs` ✓ (repo) |
| **R-8** | Linux wired e2e | `mac-explorer-osr-linux-wired-smoke.sh` + `verify-cpf2-osr-100-r8.mjs` ✓ (repo) |
| **R-9** | Üç platform roster | `mac-explorer-osr-platform-roster-smoke.sh` + `verify-cpf2-osr-100-r9.mjs` ✓ (repo) |
| **R-10** | Program-complete | `mac-explorer-osr-program-complete-smoke.sh` + `verify-cpf2-osr-100-program-complete.mjs` ✓ (repo) |

---

## R-0 — P100 kilidi

```bash
node scripts/verify-cpf2-osr-100-r0.mjs
```

---

## R-1 — view coalesce

```bash
node scripts/verify-cpf2-osr-100-r1.mjs
```

**Boot:** debounced `scheduleOsrViewportSync` (`cpf2-osr-boot-viewport-defer-v1`) yalnızca `shellBootComplete` veya ilk OSR commit sonrası — soğuk açılışta `set_view` IPC fırtınası `navigation_committed` ile yarışmaz; açılışta yalnızca `syncOsrViewportToShell` (promote öncesi).

---

## R-2 — resize / son kare ghost

```bash
bash scripts/mac-explorer-osr-resize-ghost-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-r2.mjs
```

**Kontrat:** `cpf2-osr-resize-ghost-v1` — `keepOsrFrame` + P100 `CHAIN_MATCH` + `NON_BLANK_FRAME`.

---

## R-3 — DPR / viewport stres

```bash
bash scripts/mac-explorer-osr-dpr-stress-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-r3.mjs
```

**Kontrat:** `cpf2-osr-dpr-stress-v1` — `watchOsrDprChanges` + `bundled-dpr-viewport-assert.mjs` (≥3 senaryo).

---

## R-4 — Intel CPU-OSR (LVOS = görünen piksel)

```bash
bash scripts/mac-explorer-osr-intel-lvos-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-r4.mjs
```

**Kontrat:** `cpf2-osr-intel-lvos-v1` — `intel_big_sur_embedded` matris; compositor kapalı; P100 wave6–8 CPU kapıları; HUD `chain-1:1` operatör rubric (3 ekran görüntüsü).

---

## R-5 — arm64 compositor + surface-visible

```bash
bash scripts/mac-explorer-osr-arm64-compositor-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-r5.mjs
```

**Kontrat:** `cpf2-osr-arm64-compositor-v1` — `apple_silicon_compositor` matris; `verify-explorer-osr-compositor-gate.mjs`; arm64’te GUI `surface_visible` zorunlu; x86_64’te Intel waiver (R-4).

---

## R-6 — çoklu sekme LVOS

```bash
bash scripts/mac-explorer-osr-multi-tab-lvos-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-r6.mjs
```

**Kontrat:** `cpf2-osr-multi-tab-lvos-v1` — CPF-1 `cpf1-motor-multi-tab-v1` + `cpf2OsrMultiTabLvosOk` (sekme başına ayrı `lertivaint-osr-{tab}.bgra`).

---

## R-7 — Windows OSR beta (R3w)

```bash
bash scripts/mac-explorer-osr-windows-beta-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-r7.mjs
```

**Kontrat:** `cpf2-osr-windows-beta-v1` — `lertiva-core::osr_windows` + `run-osr-e2e-wired-smoke.sh`; saha `LERTIVAINT_WINDOWS_D3D12_EXTERNAL_TEXTURE=1` (Windows).

---

## R-8 — Linux wired e2e

```bash
bash scripts/mac-explorer-osr-linux-wired-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-r8.mjs
```

**Kontrat:** `cpf2-osr-linux-wired-v1` — `cef_scm_wgpu_e2e_wired` + `osr_production`; GPU runner’da `LERTIVAINT_OSR_E2E_REQUIRE_GPU=1`.

---

## R-9 — üç platform roster

```bash
bash scripts/mac-explorer-osr-platform-roster-smoke.sh "/Applications/Lertivaint Explorer.app"
node scripts/verify-cpf2-osr-100-r9.mjs
```

**Kontrat:** `cpf2-osr-platform-roster-v1` — `verify-product-finish-pf04-osr-platforms.mjs` (macOS + Windows + Linux wired).

---

## R-10 — program kapanış

```bash
node scripts/verify-cpf2-osr-100-program-complete.mjs
bash scripts/mac-explorer-osr-program-complete-smoke.sh "/Applications/Lertivaint Explorer.app"
```

**Kontrat:** `cpf2-osr-program-complete-v1` — R-0…R-9 + `osr_competitor_gate` + C5/P100. Çoklu sekme köprüsü: `cpf2-osr-multi-tab-lvos-v1` (R-6) + CPF-3 `cpf3-fluidity-tab-sync-v1` (R-7).

Bootstrap: `data-cpf2-osr-program-complete-contract`, `data-cpf2-osr-program-ready`, `data-cpf2-osr-multi-tab-lvos-contract`, `data-cpf2-osr-multi-tab-lvos-ready`, `data-cpf2-osr-tab-sync-bridge-contract`, `data-cpf2-osr-p100-parity-percent`, `data-cpf2-osr-platform-roster-percent`, `data-cpf2-osr-chain-contract-percent`, `data-cpf2-osr-felt-chain-target-percent` (hedef **98** his).