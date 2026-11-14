# Chrome P26 (S133–S134) → main merge hattı

Plan: [SHELL_CHROME_P26.md](SHELL_CHROME_P26.md) · P25 merge: **#728**

## Yığın (alt → üst)

```text
#732 S133 download shelf inert (persist v39)
#733 S134 tur: üç panelde
#734 S135 P26 merge kapısı (bu belge) · main merge #735
```

**Merge PR:** `cursor/shell-chrome-p26-merge-7ba5` → `main` (**#735**).

**Tepede ürün diff:** `cursor/shell-chrome-p26-s134-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p26-s134-7ba5`, `cursor/shell-chrome-p26-merge-7ba5`, `cursor/shell-chrome-p26-s135-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p26-merge.mjs
```

## `main` merge sırası

1. Chrome P25 merge (**#728**)
2. Chrome P26 stack · main **#735**

Sonrası: P27 (toolbar / omnibox inert politikası).