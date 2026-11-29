# Intel Mac — beş maddelik %100 kapanış planı

Operatör hedefi: üç katman / yarış / fluidity / dağıtım / kısmi yama maddelerini **sırayla** %100’e getirmek. Her madde için tek repo kapısı (`verify-mac-explorer-maddeN-…mjs`) ve macOS saha scripti (`mac-explorer-maddeN-…-field.sh`) vardır.

| Madde | Konu | Repo kapısı | Saha %100 | Durum |
|-------|------|-------------|-----------|--------|
| **1** | Üç katmanlı mimari | `verify-mac-explorer-madde1-three-layer-100.mjs` | `mac-explorer-madde1-three-layer-100-field.sh --check --stamp` | **tamam** |
| **2** | Asenkron yarış / P0 | `verify-mac-explorer-madde2-tab-race-100.mjs` | `mac-explorer-madde2-tab-race-100-field.sh --check --stamp` | **tamam** |
| **3** | CPF-3 performans vs doğruluk | `verify-mac-explorer-madde3-fluidity-truth-100.mjs` | `mac-explorer-madde3-fluidity-truth-100-field.sh --check --stamp` | **tamam** |
| **4** | Dağıtım döngüsü | `verify-mac-explorer-madde4-distribution-wave-100.mjs` | `mac-explorer-madde4-distribution-wave-100-field.sh --check --stamp` | **tamam** |
| **5** | Kısmi yamalar (#1354+) | `verify-mac-explorer-madde5-nav-meta-guard-100.mjs` | `mac-explorer-madde5-nav-meta-guard-100-field.sh --check --stamp` | **aktif** |

## Madde 1 — Üç katmanlı mimari %100

**Kabul:** P0–P22 repo verify zinciri yeşil; saha: `mac-faz2-tab-race-field.ok` **veya** `mac-osr-tab-sync-signoff.ok` + P19 kayıt %100 + strict üç katman gate + `mac-madde1-three-layer-100.ok`.

```bash
cd ~/lertivaint && git pull origin main
node scripts/verify-mac-explorer-madde1-three-layer-100.mjs   # CI / Linux OK

# macOS saha (S1–S8, docs/osr-three-layer-tab-sync.md):
bash scripts/mac-explorer-apply-local-build.sh
bash scripts/mac-explorer-field-baseline.sh
bash scripts/mac-explorer-faz2-tab-race-field.sh
# … manuel S1–S8 …
bash scripts/mac-explorer-osr-input-diagnose.sh
bash scripts/mac-explorer-faz2-tab-race-field.sh --check --stamp
bash scripts/mac-explorer-osr-holistic-program-complete.sh --mac-field
LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT=1 bash scripts/mac-explorer-osr-strict-three-layer-gate.sh
bash scripts/mac-explorer-madde1-three-layer-100-field.sh --check --stamp
```

**Stamp:** `~/Library/Application Support/lertivaint/mac-madde1-three-layer-100.ok`

Ayrıntı: [osr-three-layer-tab-sync.md](osr-three-layer-tab-sync.md), [MAC_EXPLORER_OPERATIONS.md](MAC_EXPLORER_OPERATIONS.md) (Faz 2 + Madde 1).

## Madde 2 — Asenkron yarış / P0 %100

**Kabul:** Madde 1 stamp; repo: deferred queue + mutex + IPC recovery + Faz 2 verify; saha: son `explorer-osr-last-nav.json` içinde `deferred-navigate-in-progress` yok ve `ok: true`; `LERTIVAINT_FAZ2_TAB_RACE_STRICT=1` Faz 2 PASS; `field_signoff_ready`; son başarılı nav’dan sonra renderer crash yok; `mac-madde2-tab-race-100.ok`.

```bash
cd ~/lertivaint && git pull origin main
node scripts/verify-mac-explorer-madde2-tab-race-100.mjs

# macOS (önce Madde 1 stamp):
open -a "Lertivaint Explorer"
bash scripts/mac-explorer-osr-input-diagnose.sh
LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash scripts/mac-explorer-faz2-tab-race-field.sh --check --stamp
bash scripts/mac-explorer-madde2-tab-race-100-field.sh --check --stamp
```

**Stamp:** `~/Library/Application Support/lertivaint/mac-madde2-tab-race-100.ok`

Crash penceresi: `LERTIVAINT_MADDE2_CRASH_HOURS=24` (varsayılan).

## Madde 3 — CPF-3 performans vs doğruluk %100

**Kabul:** Madde 2 stamp; Faz 4 fluidity PASS + `mac-faz4-cpf3-fluidity-field.ok`; `cpf3-fluidity-status-last.json` içinde `live_frame_sample_count≥2` ve `fused_hz_estimate≥12`; paste §4 **unified Hz** (`saha_fused_hz` / `felt` — `pct=null` günlük export ile çelişki değil); `mac-madde3-fluidity-truth-100.ok`.

```bash
cd ~/lertivaint && git pull origin main
# F2 scroll + Hub Akıcılık, sonra:
bash scripts/mac-explorer-faz4-cpf3-fluidity-field.sh --check --stamp
bash scripts/mac-explorer-intel-paste-report.sh --refresh
bash scripts/mac-explorer-madde3-fluidity-truth-100-field.sh --check --stamp
```

**Tam program signoff (isteğe bağlı strict):** `bash scripts/mac-explorer-cpf3-field-100-signoff.sh` · `LERTIVAINT_MADDE3_STRICT=1` Madde 3 field.

**Stamp:** `mac-madde3-fluidity-truth-100.ok`

## Madde 4 — Dağıtım döngüsü %100

**Kabul:** Madde 3 stamp; `mac-explorer-field-baseline.sh` → `verdict: ALIGNED`; `quick-strings` dalga/UI tamam; nav `shell_fix_wave` = repo dalgası; `mac-madde4-distribution-wave-100.ok`.

```bash
cd ~/lertivaint && git pull origin main
bash scripts/mac-explorer-field-baseline.sh
# NEED_APPLY_LOCAL_BUILD ise:
bash scripts/mac-explorer-apply-local-build.sh
bash scripts/mac-explorer-field-baseline.sh
bash scripts/mac-explorer-madde4-distribution-wave-100-field.sh --check --stamp
```

**Stamp:** `mac-madde4-distribution-wave-100.ok`

## Madde 5 — Nav meta guard (#1354+) %100

**Kabul:** Madde 1–4 stamp; repo: committed-tab telemetry + nav IPC recovery + deferred plan + Madde 2 verify; saha: `explorer-osr-last-nav.json` yeşil, `deferred-navigate-in-progress` yok; `explorer-osr-tab-sync.json` → `field_signoff_ready` ve `active_matches_committed`; son input aktif sekmeyle uyumlu; `LERTIVAINT_FAZ2_TAB_RACE_STRICT=1` PASS; `mac-madde5-nav-meta-guard-100.ok`.

```bash
cd ~/lertivaint && git pull origin main
node scripts/verify-mac-explorer-madde5-nav-meta-guard-100.mjs

# macOS (önce Madde 4 stamp):
bash scripts/mac-explorer-osr-input-diagnose.sh
LERTIVAINT_FAZ2_TAB_RACE_STRICT=1 bash scripts/mac-explorer-faz2-tab-race-field.sh --check
bash scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh --check --stamp
LERTIVAINT_MADDE5_STRICT=1 bash scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh --check --stamp
```

**Stamp:** `mac-madde5-nav-meta-guard-100.ok` — beş madde tamamlandığında Intel gap planı saha %100 kapanır.