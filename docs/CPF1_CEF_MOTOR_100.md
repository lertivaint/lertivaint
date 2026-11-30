# CPF-1 motor (CEF) — günlük sürücü %100 planı

**Hedef:** C3 + CPF-0/1 **sözleşme %100** zaten kapalı; Chrome masaüstüne göre **hissedilen motor %100** (nav güvenilirliği, golden smoke, platform parity, bellek, uzun oturum).

**Kabuk referansı:** [CPF4_SHELL_CHROME_100.md](CPF4_SHELL_CHROME_100.md) (W1–W22). Motor planı **CPF-0 önkoşul** + **CPF-1R dalgaları** + isteğe bağlı **CPF-2/3** (OSR/akıcılık ayrı boyut; motor tablosunda çapraz not).

---

## Durum özeti (Mac operatör, kasım 2026)

| Ölçek | Chrome’a göre | Kanıt |
|-------|---------------|--------|
| **Sözleşme** | **%100** | `verify-c3-cef-competitor.mjs`, CPF-0 repo kapıları, B3/PF03 |
| **Hissedilen (motor alt kümesi)** | **~82–88%** (önce ~75–85%) | 50/50 golden bundled smoke + günlük sürücü CEF IPC; ship dalgası hizalı |
| **Hedef** | **%100** his | Bu dosyadaki **CPF-1R-0…R-10** kapanışları |

**Son kazanım (CPF-1R-1):** `mac-explorer-bundled-renderer-smoke.sh` bash 3.2 + `.mjs` sürücüler → golden URL turu ve `navigation_committed + tam çerçeve` Mac’te yeşil.

**Açık iş (his düşüren):** Big Sur günlük stabilite, bellek/uzun oturum, Win/Linux CEF parity, NTP `cef-skipped` helper uyarı gürültüsü, soğuk açılış race’leri.

---

## Ölçek ayrımı

| Ölçek | Motor (CEF) | OSR/GPU | Not |
|-------|-------------|---------|-----|
| C3 / B3 | Embed, subprocess, nav IPC | — | Sözleşme |
| CPF-0 | Ship kilidi, vitrin dalgası | OSR matris tetikler | [MAC_EXPLORER_OPERATIONS.md](MAC_EXPLORER_OPERATIONS.md) |
| CPF-1 | Sayfa render, golden URL | kısmen P100 madde 4 | **bu plan** |
| CPF-2–3 | viewport debounce | tam zincir | [EXPLORER_OSR_COMPETITOR_PARITY.md](EXPLORER_OSR_COMPETITOR_PARITY.md) |

---

## Dalga tablosu (CPF-1R)

| Dalga | Odak | Hissedilen kazanç | Verify (hedef) |
|-------|------|-------------------|----------------|
| **R-0** | CPF-0 ship: dalga sabiti, cold nav retry, operasyon doc | +2% | `verify-cpf0-ship-lock.mjs` ✓ |
| **R-1** | Golden bundled harness (mock + CEF IPC, 50 URL, bash 3.2) | +8–10% | `mac-explorer-bundled-renderer-smoke.sh` + günlük sürücü ✓ |
| **R-2** | Soğuk açılış / ilk `navigation_committed` (Finder, race yok) | +3–4% | `mac-explorer-cold-boot-bundled-smoke.sh` + `verify-cpf1-cef-motor-100-r2.mjs` |
| **R-3** | NTP `shell-ntp:cef-skipped` kontratı + helper assert gevşetme | +1–2% | `verify-cpf1-cef-motor-100-r3.mjs` ✓ (repo) |
| **R-4** | Çoklu sekme: renderer/LVOS eşlemesi, sekme başına nav | +4% | `mac-explorer-bundled-renderer-multi-tab-smoke.sh` + `verify-cpf1-cef-motor-100-r4.mjs` ✓ (repo) |
| **R-5** | **Big Sur** günlük stabilite (Helper.app, ICU, `cef_load_library`) | +5–6% | `mac-explorer-cef-big-sur-stability-smoke.sh` + `verify-cpf1-cef-motor-100-r5.mjs` ✓ (repo) |
| **R-6** | **Bellek:** helper sayısı tavanı, idle teardown, zombie politikası | +4% | `cef-motor-memory-soak-smoke.mjs` + `verify-cpf1-cef-motor-100-r6.mjs` ✓ (repo) |
| **R-7** | **Uzun oturum** (2h/4h): 200 nav, leak eşiği, stamp | +3% | `cef-motor-long-session-smoke.mjs` + `verify-cpf1-cef-motor-100-r7.mjs` ✓ (repo) |
| **R-8** | **Windows** CEF native smoke = Mac golden alt küme | +3–4% | `run-cef-windows-native-smoke.sh` + `verify-cpf1-cef-motor-100-r8.mjs` ✓ (repo) |
| **R-9** | **Linux** x86_64 CEF smoke + CI matrix satırı | +3% | `verify-b3-cef-linux-smoke.mjs` + `verify-cpf1-cef-motor-100-r9.mjs` ✓ (repo) |
| **R-10** | Program kapanış: felt rubrik **%100**, üç platform roster | kapanış | `verify-cpf1-cef-motor-100-program-complete.mjs` ✓ (repo) |

**Kümülatif his (tahmini):** ~84 (R-1 sonrası) → **%96–98** (R-9) → **%100** (R-10 operatör signoff).

---

## Faz 0 — operatör kapısı (CPF-0 önkoşul)

Madde 4 (dağıtım) stamp sonrası motor yolunun ilk saha adımı:

```bash
bash scripts/mac-explorer-cpf1-motor-faz0-field.sh --check --stamp
# İsteğe bağlı aynı oturumda golden 50:
LERTIVAINT_CPF1_FAZ0_GOLDEN=1 bash scripts/mac-explorer-cpf1-motor-faz0-field.sh --check --stamp
```

Çıktı: `mac-cpf1-motor-faz0.ok` · sonraki **Faz 1** = R-1 golden (`mac-explorer-golden-url-smoke.sh`).

## R-0 kapanış (CPF-0 — mevcut)

```bash
node scripts/verify-cpf0-ship-lock.mjs
bash scripts/cpf0-ship-lock-verify.sh "/Applications/Lertivaint Explorer.app"   # Darwin + .app
```

Zorunlu operatör:

```bash
./scripts/mac-sync-main-for-vitrin.sh
bash scripts/mac-vitrin-publish-cef-auto.sh
bash scripts/cpf0-ship-lock-verify.sh "/Applications/Lertivaint Explorer.app"
```

---

## R-1 kapanış (golden harness — Mac ✓)

```bash
bash scripts/mac-explorer-bundled-renderer-smoke.sh "/Applications/Lertivaint Explorer.app" "https://example.com/"
bash scripts/mac-explorer-golden-url-smoke.sh "/Applications/Lertivaint Explorer.app"
```

Günlük sürücü içinde 50 URL: `mac-explorer-shell-daily-driver-smoke.sh`.

Kontrat: `smoke_contract: v48-shm-best-nav-line`; sürücüler: `mac-explorer-bundled-renderer-smoke-mock.mjs`, `mac-explorer-bundled-renderer-smoke-cef.mjs`.

---

## R-2 — soğuk açılış

```bash
node scripts/verify-cpf1-cef-motor-100-r2.mjs
bash scripts/mac-explorer-cold-boot-bundled-smoke.sh "/Applications/Lertivaint Explorer.app"
# Operatör hedefi (10 tur):
LERTIVAINT_COLD_BOOT_TRIES=10 bash scripts/mac-explorer-cold-boot-bundled-smoke.sh "/Applications/Lertivaint Explorer.app"
```

| # | İş | Kod / script |
|---|-----|----------------|
| 2.1 | Dock/Finder ilk açılışta `renderer exited` = 0 (7 gün) | `CEF_COLD_NAV_ATTEMPTS` (`lertiva-bridge`) |
| 2.2 | `clear_persisted_osr_on_cef_boot` tutarlılığı | `explorer-desktop` lib.rs |
| 2.3 | Trace: ilk committed &lt; 30s | `LERTIVAINT_EXPLORER_TRACE=1 mac-explorer-launch-trace.sh` |
| 2.4 | Taze CEF profili × N bundled smoke | `mac-explorer-cold-boot-bundled-smoke.sh` (`cpf1-motor-cold-boot-v1`) |
| 2.5 | Persist HTTPS: CEF promote **parity bootstrap’tan önce** (OSR iframe ile ezilmez) | `cpf1-motor-early-cef-promote-v1` (`main.js`) |
| 2.5b | NTP boot: CEF promote **omnibox nav öncesi** (runNavigate yok) | `cpf1-motor-early-cef-prewarm-v1` (`prewarmCefOnNewTabBoot`) |
| 2.5c | Nav algısı: NTP hold + dim (`shell-progressive-nav-paint-v1`) | `verify-shell-progressive-nav-paint-v1.mjs` |
| 2.5d | S2: navPending 16ms pump + LVOS probe (`shell-nav-pending-paint-s2-v1`) | `verify-shell-nav-pending-paint-s2-v1.mjs` |
| 2.5e | Saha: NTP→HTTPS algısı + trace signoff | `mac-explorer-nav-perception-s1s2-field.sh` |
| 2.6 | `NoReply` sonrası otomatik `cef-recover` profili | CPF-0 + `renderer_navigate_tab_with_recovery` |

**Kabul:** 10 ardışık soğuk açılış, 10/10 `navigation_committed` (HTTPS veya NTP kontratı).

---

## R-3 — NTP / helper kontratı

```bash
node scripts/verify-cpf1-cef-motor-100-r3.mjs
bash scripts/mac-explorer-bundled-renderer-smoke.sh "/Applications/Lertivaint Explorer.app" "https://newtab.lertivaint/"
```

| # | İş | Not |
|---|-----|-----|
| 3.1 | NTP URL’de `paint_backend=shell-ntp:cef-skipped` → helper zorunlu **değil** | `ntpCefSkippedNavOk` |
| 3.2 | HTTPS golden’da helper + paint_tick zorunlu | mevcut CEF `.mjs` |
| 3.3 | `SMOKE_META` NTP’de `chain_nav=ok`, çıkış 0 | `mac-explorer-bundled-renderer-smoke-cef.mjs` |

---

## R-4 — çoklu sekme motoru

```bash
node scripts/verify-cpf1-cef-motor-100-r4.mjs
bash scripts/mac-explorer-bundled-renderer-multi-tab-smoke.sh "/Applications/Lertivaint Explorer.app"
cargo test -p lertiva-renderer cpf1_motor_r4_multi_tab_nav_committed
```

| # | İş | Not |
|---|-----|-----|
| 4.1 | Sekme A/B farklı URL, her ikisinde committed | `cpf1MotorMultiTabNavOk` + mock driver |
| 4.2 | LVOS `lertivaint-osr-{tab_id}.bgra` ayrı dosyalar | `cpf1_motor_r4_multi_tab_nav_committed` |
| 4.3 | iframe fastpath ↔ tam CEF yolu | [CEF_PRODUCTION.md](CEF_PRODUCTION.md) CPF-1R-4 |
| 4.4 | Kabuk multi-tab IPC (`verify-explorer-p3-tab-ipc.mjs`) | trace / startup probe |

---

## R-5 — Big Sur günlük stabilite

```bash
node scripts/verify-cpf1-cef-motor-100-r5.mjs
bash scripts/mac-explorer-preflight-big-sur-skip.sh
bash scripts/mac-explorer-cef-icu-status.sh "/Applications/Lertivaint Explorer.app/Contents/Resources/macos-beta-cef-resources"
bash scripts/mac-explorer-cef-big-sur-stability-smoke.sh "/Applications/Lertivaint Explorer.app"
```

| # | İş | Not |
|---|-----|-----|
| 5.1 | Helper.app + GPU helper stage’de | `stage-macos-cef-helper-app.sh` |
| 5.2 | `DYLD_FRAMEWORK_PATH` üretimde yok | bundled smoke yorumu + `cpf1_motor_r5_bundled_child_no_dyld_framework_inject` |
| 5.3 | Intel Big Sur: minimum OS smoke waiver CI’da ayrı etiket | `mac-explorer-preflight-big-sur-skip.sh` |

**Operatör:** 3 ardışık gün, en az 2 saat/gün kullanım, crash veya siyah ekran = 0.

---

## R-6 — bellek bütçesi

```bash
node scripts/verify-cpf1-cef-motor-100-r6.mjs
node scripts/cef-motor-memory-soak-smoke.mjs
bash scripts/mac-explorer-cef-motor-memory-soak-smoke.sh "/Applications/Lertivaint Explorer.app"
LERTIVAINT_CPF1_GOLDEN_NAV_LIMIT=50 bash scripts/mac-explorer-cef-motor-memory-soak-smoke.sh "/Applications/Lertivaint Explorer.app"
```

| # | İş | Eşik (taslak) |
|---|-----|----------------|
| 6.1 | 30 dk idle → RSS ana süreç + helper toplam | ≤ Chrome ±%25 (aynı 1 sekme) |
| 6.2 | 50 golden URL sonrası helper sayısı | ≤ başlangıç + 2 (`cpf1MotorHelperBudgetOk`) |
| 6.3 | Zombie: `mac-explorer-reset-shell-state.sh` runbook | [MAC_EXPLORER_OPERATIONS.md](MAC_EXPLORER_OPERATIONS.md) |

---

## R-7 — uzun oturum

```bash
node scripts/verify-cpf1-cef-motor-100-r7.mjs
node scripts/cef-motor-long-session-smoke.mjs
bash scripts/mac-explorer-cef-motor-long-session-smoke.sh "/Applications/Lertivaint Explorer.app"
```

| # | İş | Çıktı |
|---|-----|--------|
| 7.1 | Otomasyon: 200 rastgele golden URL (veya 50×4 tur) | `cef-motor-long-session-smoke.mjs` |
| 7.2 | Stamp: `~/Library/Application Support/lertivaint/cef-motor-long-session.ok` | `cpf1-motor-long-session-v1` |
| 7.3 | Operatör: 4h tek oturum, manuel not | backlog → R-5/R-6 |

---

## R-8 — Windows parity

```bash
node scripts/verify-cpf1-cef-motor-100-r8.mjs
node scripts/cef-motor-windows-golden-smoke.mjs
bash scripts/run-cef-windows-native-smoke.sh
```

| # | İş | Verify |
|---|-----|--------|
| 8.1 | `run-cef-windows-native-smoke.sh` golden alt küme (≥10 URL) | `cef-motor-windows-golden-smoke.mjs` |
| 8.2 | Explorer Win build path (Tauri) nav committed | B3 genişletme |
| 8.3 | Pin: [CEF_BINARY_MATRIX.md](CEF_BINARY_MATRIX.md) Win satırı | |

---

## R-9 — Linux parity

```bash
node scripts/verify-cpf1-cef-motor-100-r9.mjs
node scripts/verify-b3-cef-linux-smoke.mjs
bash scripts/run-cef-linux-native-smoke.sh
```

| # | İş | Verify |
|---|-----|--------|
| 9.1 | Linux x86_64 `third_party/cef` smoke | `verify-b3-cef-linux-smoke.mjs` |
| 9.2 | CI: rust-matrix linux + headless IPC (mock) | `.github/workflows/rust-matrix.yml` |
| 9.3 | Explorer Linux hedefi: bundled renderer mock + isteğe bağlı native | `cef-motor-linux-golden-smoke.mjs` |

---

## R-10 — program kapanış

```bash
node scripts/verify-cpf1-cef-motor-100-program-complete.mjs   # R-2…R-9 zinciri
cargo test -p lertiva-bridge cef_motor_competitor_gate       # (hedef crate testi)
node scripts/verify-c3-cef-competitor.mjs
```

**Reel his göstergesi (hedef HTML/dataset):**

- `data-cpf1-cef-motor-golden-percent` = **100**
- `data-cpf1-cef-motor-platform-parity-percent` = **100** (mac + win + linux kontrat)
- `data-cpf1-cef-motor-stability-percent` = **100** (Big Sur + bellek + uzun oturum stamp)

**Operatör checklist:** bu dosya + [MAC_EXPLORER_OPERATIONS.md](MAC_EXPLORER_OPERATIONS.md) + günlük `cpf0-ship-lock-verify.sh`.

---

## Günlük operatör (motor odaklı)

```bash
bash scripts/mac-explorer-bundled-renderer-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-golden-url-smoke.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-osr-parity-matrix.sh "/Applications/Lertivaint Explorer.app"
```

Kabuk günlük sürücü (motor alt küme dahil): `mac-explorer-shell-daily-driver-smoke.sh`.

---

## Bağımlılıklar ve sıra

```text
CPF-0 (R-0) ──► CPF-1R-1 (golden) ✓ ──► R-2…R-7 (Mac his) ──► R-8/R-9 (platform) ──► R-10
                      │
                      └──► CPF-2 OSR / CPF-3 akıcılık (paralel, motor hissin üstüne)
```

**İlgili:** [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) CPF-0/1 · [CEF_PRODUCTION.md](CEF_PRODUCTION.md) · [CEF_BINARY_MATRIX.md](CEF_BINARY_MATRIX.md) · [COMPETITOR_PARITY_100.md](COMPETITOR_PARITY_100.md) C3.