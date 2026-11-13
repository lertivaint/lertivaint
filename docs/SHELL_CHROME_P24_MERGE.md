# Chrome P24 (S127–S128) → main merge hattı

Plan: [SHELL_CHROME_P24.md](SHELL_CHROME_P24.md) · P23 merge: [SHELL_CHROME_P23_MERGE.md](SHELL_CHROME_P23_MERGE.md)

## Yığın (alt → üst)

```text
#721 S127 find-bar inert (persist v39)
#722 S128 tur: find-bar inert üç panelde
#723 S129 P24 merge kapısı (bu belge) · main merge #724
```

**Merge PR:** `cursor/shell-chrome-p24-merge-7ba5` → `main` (**#724**).

**Tepede ürün diff:** `cursor/shell-chrome-p24-s128-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p24-s128-7ba5`, `cursor/shell-chrome-p24-merge-7ba5`, `cursor/shell-chrome-p24-s129-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p24-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p24-s127` … `s128`.

## `main` merge sırası (özet)

1. Chrome P23 merge (#720)
2. Chrome P24 `#721`–`#723` · main **#724**

Sonrası: kabuk P25 planı.
