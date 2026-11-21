# Rakip olgunluğu — Kod Faz C1–C13 (%100)

**Hedef:** [COMPETITIVE_ANALYSIS.md](COMPETITIVE_ANALYSIS.md) pazar tablosundaki her boyut **Chrome / Firefox referansına göre kod sözleşmesi %100** (Ölçek C). B1–B13 ve PF01–15 tamamlandı; **C fazı** rakip yüzdesini kapatır.

**Tek komut:**

```bash
node scripts/verify-competitor-parity-100.mjs
```

Ölçek C = tanımlı MVP + genişletilmiş verify; fiziksel mağaza / WPT tam matrisi değil.

---

## Önce → sonra (pazar tahmini)

| Boyut | Chrome/Firefox’a göre (önce) | **C fazı** | Verify |
|-------|------------------------------|------------|--------|
| Rust çekirdek | ~75–85% | **C1** %100 | `verify-c1-core-competitor.mjs` |
| Kabuk | ~40–55% | **C2** | `verify-c2-shell-competitor.mjs` |
| Motor (CEF) | ~30–45% | **C3** | `verify-c3-cef-competitor.mjs` |
| Sandbox | ~30–45% | **C4** | `verify-c4-sandbox-competitor.mjs` |
| OSR → GPU | ~35–50% | **C5** | `verify-c5-osr-competitor.mjs` |
| Lertiva | ~50–65% | **C6** | `verify-c6-lertiva-competitor.mjs` |
| Dağıtım | ~40–55% | **C7** | `verify-c7-distribution-competitor.mjs` |
| SDL | ~65–75% | **C8** | `verify-c8-sdl-competitor.mjs` |
| Web uyumluluk | ~65–80% (CEF) | **C9** | `verify-c9-web-compat-competitor.mjs` |
| Uzantılar | ~5–15% | **C10** | `verify-c10-extensions-competitor.mjs` |
| DevTools | ~15–25% | **C11** | `verify-c11-devtools-competitor.mjs` |
| Mobil | ~5–10% | **C12** | `verify-c12-mobile-competitor.mjs` |
| Sync / PWA | ~15–25% | **C13** | `verify-c13-sync-competitor.mjs` |

---

## Kod Faz C1 — Rust çekirdek (rakip %100)

- `lertiva-policy` **policy.rs** satır ≥90% (`lib.rs` re-export ölçüme dahil değil; `run-coverage-smoke.sh`)
- `lertiva-net` satır ≥85%
- `lertiva-core` — `c1_core_competitor_gate` + `ipc_codec` regresyon (tüm crate %75 zorunlu değil)
- `lertiva_core::competitor_parity` — 13 boyut kaydı
- Fuzz smoke (B1) + integration testleri `crates/lertiva-policy/tests/`

**Kapanış:** `verify-c1-core-competitor.mjs`

---

## Kod Faz C2 — Kabuk (rakip %100)

- `docs/SHELL_COMPETITOR_PARITY.md` — günlük sürücü checklist (omnibox, sekme, persist, a11y) tamam
- `b2_navigation_smoke` + `c2_shell_competitor_gate` (geri/ileri stub URL modeli)

**Kapanış:** `verify-c2-shell-competitor.mjs`

---

## Kod Faz C3 — CEF motor

- B3 + PF03 üç platform pin/smoke
- CPF-1 motor R-2…R-9 + program-complete (`verify-cpf1-cef-motor-100-program-complete.mjs`)

**Kapanış:** `verify-c3-cef-competitor.mjs` (program-complete zinciri R-10’da)

---

## Kod Faz C4 — Sandbox

- B4 + PF05 BPF allowlist ≥ 12 syscall + Win/macOS `stub_gate_v2`

**Kapanış:** `verify-c4-sandbox-competitor.mjs`

---

## Kod Faz C5 — OSR → GPU

- B5 + PF04 R1/R2/R3/R3w üretim kapıları

**Kapanış:** `verify-c5-osr-competitor.mjs`

---

## Kod Faz C6 — Lertiva

- B6 + tenant header auth + `docs/LERTIVA_COMPETITOR_PARITY.md`

**Kapanış:** `verify-c6-lertiva-competitor.mjs`

---

## Kod Faz C7 — Dağıtım

- B7 + PF09 üç OS release job + updater staging

**Kapanış:** `verify-c7-distribution-competitor.mjs`

---

## Kod Faz C8 — SDL

- B8 + PF14 release threat model workflow

**Kapanış:** `verify-c8-sdl-competitor.mjs`

---

## Kod Faz C9 — Web uyumluluk (CEF)

- **≥100** kategorili fixture (`testdata/web-compat/fixtures.json`)
- B9 regresyon prosedürü

**Kapanış:** `verify-c9-web-compat-competitor.mjs`

---

## Kod Faz C10 — Uzantılar

- B10 + `docs/EXTENSIONS_COMPETITOR_PARITY.md` (MV3 alt küme = rakip %100 tanımı)
- `c10_extensions_competitor_gate` test

**Kapanış:** `verify-c10-extensions-competitor.mjs`

---

## Kod Faz C11 — DevTools

- B11 + `docs/DEVTOOLS_COMPETITOR_PARITY.md` (CEF remote, opt-in, güvenlik)

**Kapanış:** `verify-c11-devtools-competitor.mjs`

---

## Kod Faz C12 — Mobil

- B12 + `competitor_parity_meets_gate()` — kapsam dışı satırlar hariç **%100 done**

**Kapanış:** `verify-c12-mobile-competitor.mjs`

---

## Kod Faz C13 — Sync / PWA

- B13 + iki yönlü yer imi simülasyonu `c13_sync_competitor_gate`

**Kapanış:** `verify-c13-sync-competitor.mjs`

---

## Sıra (kritik yol)

```text
C3 → C5 → C2 → C1 → C4 → C9 → C10 → C6 → C7 → C8 → C11 → C12 → C13
```

Paralel mümkün; **C9 fixture** ve **C5 OSR** aynı dalda birleştirilebilir.

İlişkili: [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) · [COMPETITOR_PARITY_STATUS.md](COMPETITOR_PARITY_STATUS.md)
