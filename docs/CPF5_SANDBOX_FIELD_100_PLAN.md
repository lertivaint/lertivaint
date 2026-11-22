# CPF-5 Sandbox — saha %100 planı (SF-0…SF-6)

**Kontrat:** `cpf5-sandbox-field-100-plan-v1` · **Ölçüm:** `shell_sandbox_parity_status.field_completeness_percent` (`cpf5_field_completeness_percent`)

| Katman | Bugün (tipik günlük dmg) | Program (R0–R6) | Hedef |
|--------|--------------------------|-----------------|-------|
| Repo verify | ✓ | ~100% | koru |
| Saha / üretim | **~45–55%** | R2–R6 sözleşme ✓ | **100%** |

Rubrik (max 100): taban 25 + CEF 10 + helper 10 + site-isolation 10 + enforce 15 + seatbelt 15 + SDL 10 + izin kataloğu 5.

## Başlangıç kırılımı (yeniden değerlendirme)

| Boyut | Saha % (yaklaşık) | Eksik |
|-------|-------------------|-------|
| Program R0–R6 + panel | ~95–100 (repo) | Aggregator doğrudan R1–R5 (SF-1) |
| macOS seatbelt üretimde varsayılan | ~25–35 | `macos_seatbelt_effective: false` günlük |
| Sandbox enforce günlük dmg | ~30–40 | `sandbox_enforce_effective` çoğu kurulumda false |
| CEF helper “tam” ürün | ~60–70 | dmg matris + sürekli gate |
| Windows gerçek sandbox | ~15–20 | AppContainer / job — stub gate |
| Linux seccomp BPF üretim | ~55–65 | B4.1 zorunlu attach |
| SDL üretim gate (CPF-5R-4) | ~70 | release ritmi otomasyon |

**Günlük beta tam skor örneği (CEF+helper+SDL+izin, enforce/seatbelt kapalı):** 25+10+10+0+0+0+10+5 = **60%**; site slot dolu + enforced → +10 → **70%**.

---

## SF-0 — Ölçüm + belge (bu dal)

| # | İş | Çıktı | Verify |
|---|-----|--------|--------|
| SF-0.1 | Bu plan + `CODE_GAPS` Sandbox satırı güncelle | `docs/CPF5_SANDBOX_FIELD_100_PLAN.md` | `verify-cpf5-sandbox-field-100-plan.mjs` |
| SF-0.2 | `CPF5_SANDBOX_100.md` plan referansı | operatör tek giriş | r0 baseline |
| SF-0.3 | Hedef: saha **~50%** (ölçüm şeffaf) | matris satırı | — |

**Kapanış SF-0:** plan kontratı yeşil; matris ~45–55% yazar (stale ~25% kalkar).

---

## SF-1 — Tek komut saha zinciri

| # | İş | Hedef % | Verify |
|---|-----|---------|--------|
| SF-1.1 | `verify-cpf5-sandbox-security.mjs` → R0 + **R1–R5** + R6 | repo 100% | `verify-cpf5-sandbox-security.mjs` |
| SF-1.2 | Intel operatör script aynı sırayı kullanır | — | `mac-explorer-cpf5-intel-field-signoff-smoke.sh` |

**Kapanış SF-1:** `node scripts/verify-cpf5-sandbox-security.mjs` R1–R5’i doğrudan çalıştırır.

---

## SF-2 — macOS günlük enforce + seatbelt (saha +15+15)

| # | İş | Kod / config | Risk |
|---|-----|--------------|------|
| SF-2.1 | Gömülü `.app` child: varsayılan `LERTIVAINT_SANDBOX_ENFORCE=1` (kademeli: önce “Güvenlik” ayarı) | `renderer_env.rs`, `sandbox_enforcement_effective()` | CEF boot regresyon |
| SF-2.2 | Seatbelt: günlük dmg’de `LERTIVAINT_MACOS_SEATBELT_RENDERER=1` Info.plist / launch wrapper | `macos_seatbelt`, `macos-renderer-seatbelt.sb` | helper spawn |
| SF-2.3 | Ayarlar: “Üretim sandbox” toggle → persist + yeniden başlat kopyası | `shell-chrome.js`, persist | UX |
| SF-2.4 | R5 operatör: günlük JSON’da `macos_seatbelt_effective: true` beklenir | smoke script | — |

**Hedef saha:** ~70% → **~85–90%** (enforce+seatbelt açık, site slot dolu).

**Verify:** `verify-cpf5-sandbox-r5-seatbelt-field.mjs` + güncellenmiş `mac-explorer-cpf5-seatbelt-field-smoke.sh` + E2E `cpf5r1-macos-sandbox-settings`.

---

## SF-3 — Linux B4.1 seccomp BPF üretim

| # | İş | Verify |
|---|-----|--------|
| SF-3.1 | Renderer child’da `PR_SET_NO_NEW_PRIVS` + BPF attach (minimal allowlist) | `bpf_renderer_minimal_spec_ready` + entegrasyon test |
| SF-3.2 | `LERTIVAINT_SECCOMP_PROFILE=bpf-renderer-minimal` günlük Linux release default | `verify-b4-sandbox-linux-parity.mjs` genişletme |
| SF-3.3 | `field_tier`: `linux_capability_matrix` → `linux_seccomp_production` | r0 baseline fixture |

**Hedef:** Linux platform saha **~90–95%** (matrix + enforce path).

---

## SF-4 — Windows AppContainer / job object

| # | İş | Verify |
|---|-----|--------|
| SF-4.1 | ADR: AppContainer + restricted token + job object sınırları | `docs/adr/` |
| SF-4.2 | `PlatformSandboxPhase::WindowsStub` → `WindowsJobObject` (feature flag) | `verify-cpf5r2-windows-sandbox.mjs` sıkılaştırma |
| SF-4.3 | Explorer Win CI smoke (opsiyonel self-hosted) | yeni `verify-b4-windows-sandbox-product.mjs` |

**Hedef:** Windows saha **~80%** (stub’tan çıkış).

---

## SF-5 — CEF helper ürün güvencesi

| # | İş | Verify |
|---|-----|--------|
| SF-5.1 | Release workflow: Intel + arm64 dmg sonrası `mac-explorer-cpf5-cef-helper-smoke.sh` | GHA matrix (mac worker) |
| SF-5.2 | Helper spawn regresyon fixture genişletme | `cpf5_sandbox_r2_cef_helper` tests |
| SF-5.3 | `cef_subprocess_helper_ready` false → release blocker | `verify-b3-cef-production-smoke` cross-link |

**Hedef:** helper boyutu **~95%** (sürekli kanıt).

---

## SF-6 — SDL + çapraz platform kapanış (saha 100)

| # | İş | Verify |
|---|-----|--------|
| SF-6.1 | SDL release ritmi CI’da zorunlu (`cpf5r4`) | `verify-cpf5r4-sdl-release.mjs` blocking |
| SF-6.2 | Üç platform `field_completeness_percent` ≥ 95 ortalama; macOS günlük ≥ 95 | operatör JSON |
| SF-6.3 | CPF-5R-8 (opsiyonel): `cpf5-sandbox-field-100-signoff-v1` | yeni r8 verify + `CPF5_SANDBOX_100.md` |

**Kapanış SF-6:** `cpf5_field_completeness_percent(...)` tüm bayraklar true → **100**; `field_tier` = `production_sandbox` (macOS) / eşdeğer Win/Linux.

---

## Sıra ve bağımlılık

```text
SF-0 (belge) → SF-1 (zincir) → SF-2 (macOS) ║ SF-3 (Linux) ║ SF-4 (Win)
                              ↘ SF-5 (CEF helper matris) ↙
                                        SF-6 (100 signoff)
```

**Öncelik (ürün riski):** SF-2 → SF-5 → SF-3 → SF-4 → SF-6.

## Operatör hızlı ölçüm

```js
await window.__TAURI__.core.invoke('shell_export_sandbox_parity_status_json')
// field_completeness_percent, sandbox_enforce_effective, macos_seatbelt_effective
```

```bash
node scripts/verify-cpf5-sandbox-security.mjs
node scripts/verify-cpf5-sandbox-field-100-plan.mjs
```