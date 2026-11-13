# Ürün olgunluğu (Kod Faz B1–B13)

**Hedef:** [CODE_GAPS_FAZ_PLAN.md](CODE_GAPS_FAZ_PLAN.md) matrisindeki her boyut **ürün anlamında %100** (B kapanış kriterleri + `verify-b*`).

**Program (A):** entegrasyon E1–E13 → A0 merge sonrası `main`’de %100.  
**Ürün (B):** aşağıdaki tablo — tamamlanınca satır **Ürün %100 ✓**.

| B | Boyut | Durum | Verify |
|---|-------|-------|--------|
| B1 | Rust çekirdek | bekliyor | `verify-b1-*` (plan) |
| B2 | Kabuk | bekliyor | `verify-b2-shell-e2e.mjs` (plan) |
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

**İlerleme (bu plan dalı):** 0 / 13 satır **Ürün %100 ✓** (izleme tablosu; kod bu dalda yok).

**Ürün teslimi:** [#538](https://github.com/lertivaint/lertivaint/pull/538) (`cursor/b1-rust-product-7ba5`) — **B1–B13** kapalı; merge hattı: **#537 → integration → #477 → main → #538**.

Kritik yol: A0 merge → ürün PR #538 entegrasyona.
