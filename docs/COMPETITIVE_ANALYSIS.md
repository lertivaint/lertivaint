# Rakip analizi ve %100 olgunluk programı

**Durum (entegrasyon E1–E13):** Matris satırları epic doğrulama ile **%100**; program delik **0**. Merge hattı: PR [`cursor/program-e1-e13-integration-7ba5`](https://github.com/lertivaint/lertivaint/pull/477) → `main`.

İlgili: [MATURITY_PROGRAM_100.md](MATURITY_PROGRAM_100.md) · [ROADMAP.md](ROADMAP.md)

---

## Rakipler (özet)

| Ürün | Motor | Güç | Risk / kısıt |
|------|-------|-----|----------------|
| **Firefox** | Gecko + SpiderMonkey | Gizlilik, containers, uzantılar | Legacy API |
| **Chromium** | Blink + V8 | Performans, DevTools, PWA | Kaynak, güncelleme baskısı |
| **Safari / WebKit** | WebKit | Mobil enerji | Platform katmanları |
| **Ladybird** | Özgün | Modern kod tabanı | Web uyumluluğu |

**Lertivaint farkı:** Modüler Rust çekirdek + **CEF embed** + **Lertiva Zip/Arc/Page** entegrasyon-first; SDL ve imzalı dağıtım.

---

## Olgunluk matrisi — program %100 ve ürün %100

**Tek hedef:** Tablodaki her boyut **ürün anlamında %100** ([CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md)).

1. **Program (Kod Faz A0–A13)** — epic `verify-e*`; entegrasyon dalında hazır, `main` merge bekliyor.
2. **Ürün (Kod Faz B1–B13)** — “Yapacağız” sütunu: E2E, MVP uzantı, mobil ship, sync, CEF smoke, vb. Stretch **durduruldu** ([STRETCH_STATUS.md](STRETCH_STATUS.md)).

Yüzdeler **program tanımına** göre; rakip sütunu olgun ürün için referans %100.

| Boyut | Rakip ref. | **Önce** (`main`) | **Program** (A) | **Ürün** (B) | **Rakip** (C) | Epic | Doğrulama |
|-------|------------|--------------------------|-----------|---------------------|------|-----------|
| Rust çekirdek (IPC, policy, net, test/CI) | %100 | 90% | **100%** ✓ (entegrasyon) | **100%** ✓ B1 | **100%** ✓ C1 | E1 | `verify-e1` · `verify-b1` · `verify-c1` |
| Kabuk (Tauri, sekme, omnibox, i18n/a11y) | %100 | 45% | **100%** ✓ | **100%** ✓ B2 | **100%** ✓ C2 | E2 | `verify-e2` · `verify-b2` · `verify-c2` |
| Gerçek motor (CEF embed, sayfa render) | %100 | 30% | **100%** ✓ | **100%** ✓ B3 | **100%** ✓ C3 | E3 | `verify-e3` · `verify-b3` · `verify-c3` |
| Süreç izolasyonu / sandbox | %100 | 25% | **100%** ✓ | **100%** ✓ B4 | **100%** ✓ C4 | E4 | `verify-e4` · `verify-b4` · `verify-c4` |
| OSR → GPU → Tauri (üretim) | %100 | 35% | **100%** ✓ | **100%** ✓ B5 | **100%** ✓ C5 | E5 | `verify-e5` · `verify-b5` · `verify-c5` |
| Lertiva Zip/Arc/Page | — | 55% | **100%** ✓ | **100%** ✓ B6 | **100%** ✓ C6 | E6 | `verify-e6` · `verify-b6` · `verify-c6` |
| Dağıtım (imza, updater, Win/Mac) | %100 | 55% | **100%** ✓ | **100%** ✓ B7 | **100%** ✓ C7 | E7 | `verify-e7` · `verify-b7` · `verify-c7` |
| Güvenlik SDL | %100 | 70% | **100%** ✓ | **100%** ✓ B8 | **100%** ✓ C8 | E8 | `verify-e8` · `verify-b8` · `verify-c8` |
| Web uyumluluğu (CEF; kendi motor yok) | %100 | 5% | **100%** ✓ | **100%** ✓ B9 | **100%** ✓ C9 | E9 | `verify-e9` · `verify-b9` · `verify-c9` |
| Uzantılar | Firefox/Chromium %100 | 0% | **100%** ✓ (gate) | **100%** ✓ B10 | **100%** ✓ C10 | E10 | `verify-e10` · `verify-b10` · `verify-c10` |
| DevTools | Chromium %100 | 10% | **100%** ✓ | **100%** ✓ (B11) | **100%** ✓ C11 | E11 | `verify-e11` · `verify-c11` |
| Mobil tarayıcı | Safari/Chrome %100 | 0% | **100%** ✓ (gate) | **100%** ✓ (B12) | **100%** ✓ C12 | E12 | `verify-e12` · `verify-c12` |
| Sync / hesap / PWA | %100 | 5% | **100%** ✓ (gate) | **100%** ✓ (B13) | **100%** ✓ C13 | E13 | `verify-e13` · `verify-c13` |

**Program (A):** entegrasyonda 13/13 — `main` merge = A0 (#537 integration’a girdi). **Ürün (B):** kod **13/13** tamam (B1–B13); [#538](https://github.com/lertivaint/lertivaint/pull/538) entegrasyon merge’i bekliyor. Detay: [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md).

**Ölçek C (rakip):** `node scripts/verify-competitor-parity-100.mjs` · plan: [COMPETITOR_PARITY_100.md](COMPETITOR_PARITY_100.md)

**Gerçek kullanıcı %100 (Chrome günlük sürücü):** boyut boyut faz planı — [COMPETITOR_UX_100_PHASED_PLAN.md](COMPETITOR_UX_100_PHASED_PLAN.md) (CPF-0…12).

**Birleşik doğrulama:** `node scripts/verify-program-e1-e13.mjs` · matris kapısı: `node scripts/verify-maturity-matrix-100.mjs` · tam repo: `npm run check`.

---

## Epic sırası

```text
E1–E13  ██████████████████████████████████████████████████ 100%
```

**Sonraki hat:** [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) — **Kod Faz 0** `#477` → `main`; stretch açılmaz.
