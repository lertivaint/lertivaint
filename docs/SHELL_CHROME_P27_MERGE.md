# Chrome P27 (S136–S137) → main merge hattı

Plan: [SHELL_CHROME_P27.md](SHELL_CHROME_P27.md) · P26 merge: **#735**

## Yığın (alt → üst)

```text
cursor/shell-chrome-p27-s136-7ba5 — S136 tab strip + omnibox inert (persist v39)
cursor/shell-chrome-p27-s137-7ba5 — S137 tur: üç panelde
cursor/shell-chrome-p27-s138-7ba5 — S138 P27 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p27-merge-7ba5` → `main`.

**Tepede ürün diff:** `cursor/shell-chrome-p27-s137-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p27-s136-7ba5`, `cursor/shell-chrome-p27-s137-7ba5`, `cursor/shell-chrome-p27-merge-7ba5`, `cursor/shell-chrome-p27-s138-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p27-merge.mjs
```

## `main` merge sırası

1. Chrome P26 merge (**#735**)
2. Chrome P27 stack · merge dalı `cursor/shell-chrome-p27-merge-7ba5`

Sonrası: P28 (nav chrome / `#nav-form` inert — panel toggle’ları koruyarak).