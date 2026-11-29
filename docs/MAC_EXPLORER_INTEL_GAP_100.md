# Intel Mac — beş maddelik %100 kapanış planı

Operatör hedefi: üç katman / yarış / fluidity / dağıtım / kısmi yama maddelerini **sırayla** %100’e getirmek. Her madde için tek repo kapısı (`verify-mac-explorer-maddeN-…mjs`) ve macOS saha scripti (`mac-explorer-maddeN-…-field.sh`) vardır.

| Madde | Konu | Repo kapısı | Saha %100 | Durum |
|-------|------|-------------|-----------|--------|
| **1** | Üç katmanlı mimari | `verify-mac-explorer-madde1-three-layer-100.mjs` | `mac-explorer-madde1-three-layer-100-field.sh --check --stamp` | **aktif** |
| **2** | Asenkron yarış / P0 | (Madde 2 PR) `madde2-tab-race-100` | Faz 2 strict + deferred/stale otomasyon | sırada |
| **3** | CPF-3 performans vs doğruluk | `madde3-fluidity-truth-100` | unified Hz paste + signoff | sırada |
| **4** | Dağıtım döngüsü | `madde4-distribution-wave-100` | baseline + apply zorunlu kapı | sırada |
| **5** | Kısmi yamalar (#1354+) | `madde5-nav-meta-guard-100` | tüm platform saha parity | sırada |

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