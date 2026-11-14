# Chrome P12 (S91–S92) → main merge hattı

Plan: [SHELL_CHROME_P12.md](SHELL_CHROME_P12.md) · P11 merge: [SHELL_CHROME_P11_MERGE.md](SHELL_CHROME_P11_MERGE.md)

## Yığın (alt → üst)

```text
#672 S91 toggle aria-expanded + aria-controls (persist v39)
#673 S92 tur: site izinleri + ayarlar aria-expanded
#674 S93 P12 merge kapısı (bu belge) · main merge #675
```

**Merge PR:** `cursor/shell-chrome-p12-merge-7ba5` → `main` (**#675**).

**Tepede ürün diff:** `cursor/shell-chrome-p12-s92-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p12-s92-7ba5`, `cursor/shell-chrome-p12-merge-7ba5`, `cursor/shell-chrome-p12-s93-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p12-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p12-s91` … `s92`.

## `main` merge sırası (özet)

1. Chrome P11 merge (#670–#671)
2. Chrome P12 `#672`–`#674` (bu PR yığını) · main **#675**

Sonrası: kabuk P13 / motor derinliği ayrı plan; kabuk P12 (S91–S92) tamamlanmış kabul edilir.
