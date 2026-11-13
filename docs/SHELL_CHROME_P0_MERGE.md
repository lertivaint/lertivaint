# Chrome P0 (S12–S14) → ürün merge hattı

Plan: [SHELL_CHROME_P0.md](SHELL_CHROME_P0.md) · Ürün merge: [SHELL_PRODUCT_MERGE.md](SHELL_PRODUCT_MERGE.md)

## Yığın (alt → üst)

```text
#582 shell-product-merge → main (S0–S10 kapı)
#583 S12 kapatılan sekme
#585 S13 yer imi klasörü
#586 S14 geçmiş + izinler
#587 S15 P0 merge kapısı (bu belge)
```

**Merge PR:** [#587](https://github.com/lertivaint/lertivaint/pull/587) · `cursor/shell-chrome-p0-merge-7ba5`

**Tepede ürün diff:** `cursor/shell-chrome-p0-s14-7ba5` (persist v9, S12–S14).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p0-s14-7ba5`, `cursor/shell-chrome-p0-merge-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p0-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p0.mjs` + `verify-b2-shell-e2e.mjs`.

## Sonrası

- P1 kabuk derinliği (profil, ayarlar) ayrı faz belgesi
- `main` merge sırası: önce #582 yığını, sonra Chrome P0 (#583–#587)
