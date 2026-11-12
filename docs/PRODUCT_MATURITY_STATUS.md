# Ürün olgunluğu (Kod Faz B1–B13)

**Hedef:** [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) matrisindeki her boyut **ürün anlamında %100** (B kapanış kriterleri + `verify-b*`).

**Program (A):** entegrasyon E1–E13 → A0 merge sonrası `main`’de %100.  
**Ürün (B):** aşağıdaki tablo — tamamlanınca satır **Ürün %100 ✓**.

| B | Boyut | Durum | Verify |
|---|-------|-------|--------|
| B1 | Rust çekirdek | Ürün %100 ✓ | `verify-b1-core-product.mjs` |
| B2 | Kabuk | Ürün %100 ✓ | `verify-b2-shell-e2e.mjs` |
| B3 | CEF motor | Ürün %100 ✓ | `verify-b3-cef-production-smoke.mjs` |
| B4 | Sandbox | Ürün %100 ✓ | `verify-b4-sandbox-linux-parity.mjs` |
| B5 | OSR → GPU | Ürün %100 ✓ | `verify-b5-osr-product.mjs` |
| B6 | Lertiva | Ürün %100 ✓ | `verify-b6-lertiva-roundtrip.mjs` |
| B7 | Dağıtım | Ürün %100 ✓ | `verify-b7-distribution-product.mjs` |
| B8 | SDL | Ürün %100 ✓ | `verify-b8-sdl-product.mjs` |
| B9 | Web uyumluluk | Ürün %100 ✓ | `verify-b9-web-compat-product.mjs` |
| B10 | Uzantılar | bekliyor | [EXTENSIONS_MVP100.md](EXTENSIONS_MVP100.md) + `verify-b10-extensions-mvp.mjs` (plan) |
| B11 | DevTools | bekliyor | `verify-b11-devtools-smoke.mjs` (plan) |
| B12 | Mobil | bekliyor | `verify-b12-mobile-ship-gate.mjs` (plan) |
| B13 | Sync / PWA | bekliyor | `verify-b13-sync-mvp.mjs` (plan) |

**İlerleme:** 9 / 13 ürün fazı kapandı (otomatik: `verify-product-maturity-100.mjs`).

Kritik yol: A0 → **B5, B3, B2** → **B10, B12, B13** → B7 → kalan.
