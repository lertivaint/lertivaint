# CPF-9 Sync / PWA — saha %100 planı (SP-0…SP-6)

**Kontrat:** `cpf9-sync-field-100-plan-v1` · **Ölçüm (hedef):** `shell_sync_pwa_parity_status.field_completeness_percent` (`cpf9_field_completeness_percent` — SP-2+)

| Katman | Bugün (tipik günlük dmg) | Program (R0–R6) | Hedef |
|--------|--------------------------|-----------------|-------|
| Repo verify | ✓ | CPF-9R + `verify-cpf9-sync-pwa.mjs` | koru |
| Saha / üretim | **~0–25** | C13/B13 verify ✓ | **100%** |

Rubrik (hedef max 100, kademeli): roundtrip fixture 15 + yerel okuma listesi 15 + export/import 15 + PWA manifest 15 + offline shell 10 + auth stub 10 + üretim kapısı 20 (taban 10).

## Başlangıç kırılımı

| Boyut | Saha % (yaklaşık) | Eksik |
|-------|-------------------|-------|
| Program CPF-9R-7 + verify zinciri | ~90–100 (repo) | Günlük `LERTIVAINT_SYNC_PWA_STRICT` kapalı |
| B13 iki cihaz round-trip | ~5–15 | Operatör export/import kaydı |
| PWA install / SW stub | ~10–20 | Canlı install smoke |
| C13 competitor bundle | ~10–25 | Tam B13+C13 günlük |
| Üretim kapısı | ~0–10 | Strict + PWA ack + local-only |

**Günlük beta örnek (yerel-only, strict kapalı):** 10+15+15+10+10+10+0 = **~70%** tavan (rubrik tamamlandığında).

---

## SP-0 — Ölçüm + belge (bu dal) ✓ kod

| # | İş | Çıktı | Verify |
|---|-----|--------|--------|
| SP-0.1 | Bu plan + matris | `docs/CPF9_SYNC_FIELD_100_PLAN.md` | `verify-cpf9-sync-field-100-plan.mjs` |
| SP-0.2 | `CPF9_SYNC_100.md` plan referansı | operatör tek giriş | `verify-cpf9-sync-pwa.mjs` |
| SP-0.3 | `CODE_GAPS` güncel saha bandı | ~0–25% yazar | — |

**Kapanış SP-0:** plan kontratı yeşil.

---

## SP-1 — Tek komut saha zinciri ✓ kod

| # | İş | Verify |
|---|-----|--------|
| SP-1.1 | `verify-cpf9-sync-pwa.mjs` → plan + C13 + B13 + CPF-9R-7 | `verify-cpf9-sync-pwa.mjs` |
| SP-1.2 | Intel operatör script aynı sırayı kullanır | `mac-explorer-cpf9-intel-field-signoff-smoke.sh` · `verify-cpf9-intel-field-chain.mjs` |

**Kontrat SP-1.2:** `cpf9-intel-field-chain-v1`

---

## SP-2 — B13 round-trip saha

| # | İş | Verify |
|---|-----|--------|
| SP-2.1 | Operatör iki cihaz JSON + B13 smoke | `verify-cpf9-sync-sp2-b13-production-gate.mjs` · `mac-explorer-cpf9-b13-field-smoke.sh` |

**Kontrat:** `cpf9-sync-sp2-b13-production-v1` · **Saha:** `cpf9-sync-b13-field-v1` · **Tam mod:** `CPF9_B13_FIELD_ROUNDTRIP_FULL=1`

---

## SP-3 — PWA install saha

| # | İş | Verify |
|---|-----|--------|
| SP-3.1 | Manifest + SW + operatör install kaydı | `verify-cpf9-sync-sp3-pwa-production-gate.mjs` · `mac-explorer-cpf9-pwa-field-smoke.sh` |

**Kontrat:** `cpf9-sync-sp3-pwa-production-v1` · **Saha:** `cpf9-sync-pwa-field-v1` · **Tam mod:** `CPF9_PWA_FIELD_INSTALL_FULL=1`

---

## SP-4 — C13 competitor saha

| # | İş | Verify |
|---|-----|--------|
| SP-4.1 | C13 bundle + operatör kayıt | `verify-cpf9-sync-sp4-c13-production-gate.mjs` · `mac-explorer-cpf9-c13-field-smoke.sh` |

**Kontrat:** `cpf9-sync-sp4-c13-production-v1` · **Saha:** `cpf9-sync-c13-field-v1` · **Tam mod:** `CPF9_C13_FIELD_COMPETITOR_FULL=1`

---

## SP-5 — Üretim kapısı günlük sürücüde

| # | İş | Verify |
|---|-----|--------|
| SP-5.1 | `LERTIVAINT_SYNC_PWA_STRICT=1` + operatör kayıt | `verify-cpf9-sync-sp5-production-gate.mjs` · `mac-explorer-cpf9-production-gate-field-smoke.sh` |

**Kontrat:** `cpf9-sync-sp5-production-gate-v1` · **Saha:** `cpf9-sync-production-gate-field-v1` · **Tam mod:** `CPF9_SYNC_PWA_PRODUCTION_GATE_FIELD_FULL=1`

---

## SP-6 — Çapraz platform saha %100 signoff

| # | İş | Verify |
|---|-----|--------|
| SP-6.1 | SP-0…SP-5 + CPF-9R-7 program bundle | `verify-cpf9-sync-sp6-field-100-signoff.mjs` |
| SP-6.2 | Operatör: `field_completeness_percent` ≥ 95 | `mac-explorer-cpf9-sync-field-100-signoff.sh` |

**Kontrat:** `cpf9-sync-field-100-signoff-v1` · **Kayıt:** `cpf9-sync-field-100-signoff-last.json` · **Status:** `cpf9-sync-status-last.json` (`shell_export_sync_pwa_parity_status_json`)

---

## Sıra ve bağımlılık

```text
SP-0 (belge) → SP-1 (zincir) → SP-2 (B13) ║ SP-3 (PWA) ║ SP-4 (C13)
                              ↘ SP-5 (strict gate) ↙
                                        SP-6 (100 signoff)
```

## Operatör hızlı ölçüm (hedef)

```js
await window.__TAURI__.core.invoke('shell_sync_pwa_parity_status')
```

```bash
node scripts/verify-cpf9-sync-pwa.mjs
bash scripts/mac-explorer-cpf9-intel-field-signoff-smoke.sh "/Applications/Lertivaint Explorer.app"
```