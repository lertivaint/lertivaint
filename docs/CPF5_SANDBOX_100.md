# CPF-5 Sandbox — %100 program (R0–R6)

**Kontrat:** `cpf5-sandbox-v1` · **Baz çizgi:** `cpf5-sandbox-baseline-v1` (CPF-5R-0) · **Program kapanış:** `cpf5-sandbox-r6-program-v1` · **Saha %100 plan:** [CPF5_SANDBOX_FIELD_100_PLAN.md](CPF5_SANDBOX_FIELD_100_PLAN.md) (`cpf5-sandbox-field-100-plan-v1`) · **Saha %100 signoff (R8 / SF-6):** `cpf5-sandbox-field-100-signoff-v1`

| Katman | Açıklama |
|--------|----------|
| C4 + CPF-5R-0…7 | Repo verify — fixture / ADR / panel yüzeyi |
| Saha | `shell_sandbox_parity_status` → `field_tier`, `field_completeness_percent` |

**Operatör dosyası:** `~/Library/Application Support/lertivaint/cpf5-sandbox-status-last.json` (`shell_export_sandbox_parity_status_json`).

## Fazlar

| Faz | Dalga hedefi | İş | Verify |
|-----|--------------|-----|--------|
| **R0** | Baz çizgi | Effective sandbox IPC + saha rubrik + export JSON | `verify-cpf5-sandbox-r0-baseline.mjs` |
| **R1** | Dürüst UI | Ayarlar: tier/saha %, enforce/seatbelt, helper basename (tr/en) | `verify-cpf5-sandbox-r1-macos-ui.mjs` + `verify-cpf5r1-macos-sandbox.mjs` |
| **R2** | CEF helper saha | `.app` helper spawn smoke + operatör JSON | `mac-explorer-cpf5-cef-helper-smoke.sh` · `verify-cpf5-sandbox-r2-cef-helper-field.mjs` |
| **R3** | Site isolation | 2 origin, `active_site_slots` ≥ 2 | `mac-explorer-cpf5-site-isolation-smoke.sh` · `verify-cpf5-sandbox-r3-site-isolation-field.mjs` |
| **R4** | Güvenlik paneli | mixed content + site izinleri (Ayarlar + ⋮ panel) | `mac-explorer-cpf5-security-panel-field-smoke.sh` · `verify-cpf5-sandbox-r4-security-panel-field.mjs` · `verify-cpf5r3-security-panel.mjs` |
| **R5** | Seatbelt kademeli | opt-in `LERTIVAINT_MACOS_SEATBELT_RENDERER=1` + profil | `mac-explorer-cpf5-seatbelt-field-smoke.sh` · `verify-cpf5-sandbox-r5-seatbelt-field.mjs` |
| **R6** | Program kapanış | R0–R5 aggregate + CPF-5R-7 competitor zinciri | `verify-cpf5-sandbox-r6-program-signoff.mjs` · `mac-explorer-cpf5-sandbox-program-r6-signoff.sh` · `verify-cpf5r7-program-signoff.mjs` |
| **R8 (SF-6)** | Saha %100 signoff | SF-0…SF-5 + SDL CI + çapraz platform hedefleri | `verify-cpf5-sandbox-sf6-field-100-signoff.mjs` · `mac-explorer-cpf5-sandbox-field-100-signoff.sh` · `cpf5-sandbox-field-100-mock-smoke.mjs` |

## R0 alanları (`shell_sandbox_parity_status`)

| Alan | Anlam |
|------|--------|
| `sandbox_enforce_effective` | Günlük child’da gerçek enforce (dmg’de çoğu `false`) |
| `macos_seatbelt_effective` | Seatbelt gerçekten isteniyor mu |
| `macos_desktop_beta` / `macos_embedded_cef_in_app` | Beta yolu |
| `field_tier` | `beta_daily` \| `production_sandbox` \| `linux_capability_matrix` \| … |
| `field_completeness_percent` | Operatör rubrik 0–100 (~45 beta Intel) |

## Intel daily

```bash
node scripts/verify-cpf5-sandbox-r6-program-signoff.mjs
bash scripts/mac-explorer-cpf5-sandbox-program-r6-signoff.sh "/Applications/Lertivaint Explorer.app"
bash scripts/mac-explorer-cpf5-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```

**R2 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf5-cef-helper-smoke-last.json` (`mac-explorer-cpf5-cef-helper-smoke.sh`).

**R3 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf5-site-isolation-smoke-last.json` — günlük Explorer’da `shell_sandbox_parity_status.active_site_slots` ≥ 2 (iki farklı origin sekmesi).

**R4 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf5-security-panel-smoke-last.json` — `bash scripts/mac-explorer-cpf5-security-panel-field-smoke.sh`; günlük: Ayarlar → Motor ve güvenlik (mixed content + izin satırları), ⋮ → Site izinleri paneli.

**R5 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf5-seatbelt-smoke-last.json` — **SF-2:** Ayarlar → Üretim sandbox varsayılan **açık** (`production_sandbox_enabled`); yeniden başlat sonrası `macos_seatbelt_effective: true` beklenir. Kapalı saha: env `LERTIVAINT_PRODUCTION_SANDBOX=0` veya ayar kutusu.

**R6 operatör dosyası:** `~/Library/Application Support/lertivaint/cpf5-sandbox-program-signoff-last.json` — R0–R5 saha JSON’larının varlık özeti + `verify-cpf5r7-program-signoff.mjs` referansı (`mac-explorer-cpf5-sandbox-program-r6-signoff.sh`).

**R8 (SF-6) operatör:** `bash scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh "/Applications/Lertivaint Explorer.app"` · dosya: `~/Library/Application Support/lertivaint/cpf5-sandbox-field-100-signoff-last.json` — macOS `field_completeness_percent` + `field_tier`; önce Explorer’da `shell_export_sandbox_parity_status_json`.

### Terminal saha %100 (`cpf5-sandbox-field-100-terminal-v1`)

Explorer **kapalıyken** (Hub / GUI sekme yok):

```bash
cd ~/lertivaint && git pull origin main
bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh "/Applications/Lertivaint Explorer.app"
# veya tek rapor:
bash scripts/mac-explorer-intel-paste-report.sh --refresh --sandbox
```

`.app` içindeki `explorer-desktop`, repodaki `LERTIVAINT_CPF5_SANDBOX_FIELD_EXPORT=1` desteğine sahip olmalı (yeni dmg **veya** yerel release build). Eski 0.0.43 dmg’de yalnızca script yetmez:

```bash
eval "$(bash scripts/mac-explorer-build-headless-export-binary.sh)"
bash scripts/mac-explorer-cpf5-sandbox-field-100-terminal.sh
```

Script: iki origin headless navigate, SDL ölçüm env, parity JSON, signoff; persist `production_sandbox_enabled=0` bırakır.

### Saha export protokolü (`cpf5-sandbox-saha-export-v1`)

**Faz 2 — CPF-3 field signoff sonrası:**

1. Geliştirici yüzeyi açık (Ayarlar → Sistem → Geliştirici ve operatör)  
2. Hub → **Sandbox saha dışa aktar** → `cpf5-sandbox-status-last.json`  
3. (Önerilen) İki origin: `https://example.com/` + `https://developer.mozilla.org/`  
4. `bash scripts/mac-explorer-cpf5-sandbox-field-100-signoff.sh`  
5. Zincir: `bash scripts/mac-explorer-parity-faz1-faz2-operator.sh "/Applications/Lertivaint Explorer.app"`

Web Inspector (salt okunur konsolda invoke yoksa yalnızca hub export):

```js
await window.__TAURI__.core.invoke('shell_export_sandbox_parity_status_json')
```

## Bağımlılık

CPF-1 motor güvenilir → CPF-5 saha. CPF-4 izin UI → R4 panel.