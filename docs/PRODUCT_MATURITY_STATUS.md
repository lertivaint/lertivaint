# Ürün olgunluğu (Kod Faz B1–B13)

**Hedef:** [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) matrisindeki her boyut **ürün anlamında %100** (B kapanış kriterleri + `verify-b*`).

**Program (A):** entegrasyon E1–E13 → A0 merge sonrası `main`’de %100.  
**Ürün (B):** aşağıdaki tablo — tamamlanınca satır **Ürün %100 ✓**.

| B | Boyut | Durum | Verify |
|---|-------|-------|--------|
| B1 | Rust çekirdek | Ürün %100 ✓ | `verify-b1-core-product.mjs` |
| B2 | Kabuk | Ürün %100 ✓ | `verify-b2-shell-e2e.mjs` |
| B3 | CEF motor | bekliyor | `verify-b3-cef-production-smoke.mjs` (plan) |
| B4 | Sandbox | bekliyor | `verify-b4-sandbox-linux-parity.mjs` (plan) |
| B5 | OSR → GPU | bekliyor | E5 + [OSR_HARDWARE_MATRIX.md](OSR_HARDWARE_MATRIX.md) |
| B6 | Lertiva | bekliyor | `verify-b6-lertiva-roundtrip.mjs` (plan) |
| B7 | Dağıtım | bekliyor | E7 + release kanıtı |
| B8 | SDL | bekliyor | E8 + schedule |
| B9 | Web uyumluluk | bekliyor | E9 + fixture eşiği |
| B10 | Uzantılar | bekliyor | [EXTENSIONS_MVP100.md](EXTENSIONS_MVP100.md) + `verify-b10-extensions-mvp.mjs` (plan) |
| B11 | DevTools | bekliyor | `verify-b11-devtools-smoke.mjs` (plan) |
| B12 | Mobil | bekliyor | `verify-b12-mobile-ship-gate.mjs` (plan) |
| B13 | Sync / PWA | bekliyor | `verify-b13-sync-mvp.mjs` (plan) |

**İlerleme:** 2 / 13 ürün fazı kapandı (otomatik: `verify-product-maturity-100.mjs`).

Kritik yol: A0 → **B5, B3, B2** → **B10, B12, B13** → B7 → kalan.
