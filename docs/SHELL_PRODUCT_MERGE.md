# Kabuk ürün S0–S10 → `main`

Plan: [SHELL_PRODUCT_100.md](SHELL_PRODUCT_100.md) · D100: [SHELL_PRODUCT_D100.md](SHELL_PRODUCT_D100.md)

## Yığın (merge sırası)

Alttan üste squash-merge (veya stack merge):

```text
#571 S1 → main
#572 S2 → #571
#573 S3 → #572
#575 S4 → #573
#576 S5 → #575
#577 S6 → #576
#578 S7 → #577
#579 S8 → #578
#580 S9 → #579
#581 S10 → #580
```

**Tek PR ile `main`:** [#581](https://github.com/lertivaint/lertivaint/pull/581) dalı `cursor/shell-product-s10-7ba5` (yığın tepesi; S0–S10 tam diff).

**Merge kapısı (`main`):** [#582](https://github.com/lertivaint/lertivaint/pull/582) — `cursor/shell-product-merge-7ba5` (CI branch sözleşmesi + `verify-shell-product-merge.mjs`; ürün diff’i #581 ile birlikte).

## CI tetikleyici

PR’lar `cursor/shell-product-s10-7ba5` veya `cursor/shell-product-merge-7ba5` hedeflerinde `check` / `rust` / `web-compat` / `rust-matrix` çalışır.

## Merge öncesi yerel kapı

```bash
node scripts/verify-shell-product-merge.mjs
```

Bu script: CI branch sözleşmesi + `verify-b2-shell-e2e.mjs` (S10 dahil).

## `main` sonrası

- B2 verify yeşil kalmalı (`verify-b2-shell-e2e.mjs`)
- D100 stub’ları yalnızca `cursor/cef-d100-*` dallarında
- Chrome P0: [SHELL_CHROME_P0_MERGE.md](SHELL_CHROME_P0_MERGE.md) (#583–#587)
