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
| Program R0–R8 + panel | ~95–100 (repo) | Günlük dmg enforce/seatbelt kapalı → saha düşük |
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
| SF-1.2 | Intel operatör script aynı sırayı kullanır | ✓ | `mac-explorer-cpf5-intel-field-signoff-smoke.sh` · `verify-cpf5-sandbox-sf1-intel-field-chain.mjs` |

**Kontrat SF-1.2:** `cpf5-sandbox-sf1-intel-field-chain-v1`

**Kapanış SF-1:** `node scripts/verify-cpf5-sandbox-security.mjs` R1–R5’i doğrudan çalıştırır; Intel script yalnızca aggregator + R7 + saha smokes + R6/R8 (R1–R5 tekrar yok).

---

## SF-2 — macOS günlük enforce + seatbelt (saha +15+15) ✓ kod

| # | İş | Durum |
|---|-----|--------|
| SF-2.1 | `production_sandbox_enabled` + `sync_production_sandbox_process_env` + `sandbox_enforcement_effective` | ✓ |
| SF-2.2 | Gömülü child `renderer_env.rs` prod pref → enforce/seatbelt `1` | ✓ |
| SF-2.3 | Ayarlar → Motor ve güvenlik toggle + persist | ✓ |
| SF-2.4 | R5 operatör yeniden başlat sonrası `macos_seatbelt_effective: true` | ✓ doküman |

**Kontrat:** `cpf5-sandbox-sf2-production-v1` · **Verify:** `verify-cpf5-sandbox-sf2-macos-production.mjs`

**Hedef saha:** ~70% → **~85–90%** (enforce+seatbelt açık, site slot dolu; yeniden başlat gerekir).

**Saha doğrulama (Mac dmg):** ayar açık → yeniden başlat → `shell_export_sandbox_parity_status_json` → enforce+seatbelt true.

---

## SF-3 — Linux B4.1 seccomp BPF üretim ✓ kod

| # | İş | Durum |
|---|-----|--------|
| SF-3.1 | `linux_seccomp.rs` — `PR_SET_NO_NEW_PRIVS` + BPF attach (`explorer-renderer`) | ✓ |
| SF-3.2 | Varsayılan profil: `bpf-renderer-minimal` (enforce / production sandbox ayarı) | ✓ |
| SF-3.3 | `field_tier`: `linux_seccomp_production` | ✓ |

**Kontrat:** `cpf5-sandbox-sf3-linux-seccomp-v1` · **Verify:** `verify-cpf5-sandbox-sf3-linux-seccomp.mjs`

**Hedef:** Linux saha **~90–95%** (enforce + matris). Sıkı BPF allowlist: `LERTIVAINT_SECCOMP_BPF_STRICT` (sonraki daraltma).

---

## SF-4 — Windows AppContainer / job object ✓ kod

| # | İş | Durum |
|---|-----|--------|
| SF-4.1 | ADR-469: Job Object + AppContainer yolu | ✓ |
| SF-4.2 | `WindowsJobObject` faz + `windows_sandbox.rs` attach | ✓ |
| SF-4.3 | `verify-b4-windows-sandbox-product.mjs` (Win smoke opsiyonel) | ✓ |

**Kontrat:** `cpf5-sandbox-sf4-windows-job-v1` · **Verify:** `verify-cpf5-sandbox-sf4-windows-job.mjs`

**Hedef:** Windows saha **~80%** · AppContainer daraltma B4.3.

---

## SF-5 — CEF helper ürün güvencesi ✓ kod

| # | İş | Durum |
|---|-----|--------|
| SF-5.1 | `rust-matrix` aarch64 + x86_64 dmg sonrası release gate | ✓ |
| SF-5.2 | R2 fixture: `release_matrix_arch_tags` + SF-5 kontrat | ✓ |
| SF-5.3 | B3 `cef_subprocess_helper_ready` release blocker | ✓ |

**Kontrat:** `cpf5-sandbox-sf5-cef-release-v1` · **Verify:** `verify-cpf5-sandbox-sf5-cef-helper-release.mjs`

**Hedef:** helper boyutu **~95%** (tag release `LERTIVAINT_CPF5_HELPER_RELEASE_STRICT=1`).

---

## SF-6 — SDL + çapraz platform kapanış (saha 100) ✓ kod

| # | İş | Durum |
|---|-----|--------|
| SF-6.1 | `check` workflow: `verify-cpf5r4` + SF-6 signoff | ✓ |
| SF-6.2 | Operatör hedefleri: macOS ≥95, Linux ≥95, Win ≥80, ortalama ≥95 | ✓ (`sandbox.rs`) |
| SF-6.3 | R8 signoff kontrat + mock smoke | ✓ |

**Kontrat:** `cpf5-sandbox-field-100-signoff-v1` · **Verify:** `verify-cpf5-sandbox-sf6-field-100-signoff.mjs`

**Kapanış (repo):** rubrik tavanı **100**; kontrat + mock smoke + CI yeşil.

**Kapanış (saha / operatör):** `mac-explorer-cpf5-sandbox-field-100-signoff.sh` → `cpf5-sandbox-field-100-signoff-last.json`; `field_completeness_percent` ≥ 95 ve `field_tier`: `production_sandbox` (macOS günlük).

| # | Operatör | Verify |
|---|----------|--------|
| SF-6.4 | Export + R8 signoff script | `mac-explorer-cpf5-sandbox-field-100-signoff.sh` |
| SF-1.2 | Intel zincir: security aggregator + R8 | `mac-explorer-cpf5-intel-field-signoff-smoke.sh` |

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