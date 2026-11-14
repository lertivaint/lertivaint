# Chrome P28 (S139–S140) → main merge hattı

Plan: [SHELL_CHROME_P28.md](SHELL_CHROME_P28.md) · P27 merge: **#737**

## Yığın (alt → üst)

```text
cursor/shell-chrome-p28-s139-7ba5 — S139 nav-form chrome inert (persist v39)
cursor/shell-chrome-p28-s140-7ba5 — S140 tur: üç panelde
cursor/shell-chrome-p28-s141-7ba5 — S141 P28 merge kapısı
```

**Merge PR:** `cursor/shell-chrome-p28-merge-7ba5` → `main`.

**Tepede ürün diff:** `cursor/shell-chrome-p28-s140-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p28-s139-7ba5`, `cursor/shell-chrome-p28-s140-7ba5`, `cursor/shell-chrome-p28-merge-7ba5`, `cursor/shell-chrome-p28-s141-7ba5`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p28-merge.mjs
```

## `main` merge sırası

1. Chrome P27 merge (**#737**)
2. Chrome P28 stack · `cursor/shell-chrome-p28-merge-7ba5`

Sonrası: P29 — bkz. [SHELL_CHROME_P29_MERGE.md](SHELL_CHROME_P29_MERGE.md).