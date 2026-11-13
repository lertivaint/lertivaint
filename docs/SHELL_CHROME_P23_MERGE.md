# Chrome P23 (S124–S125) → main merge hattı

Plan: [SHELL_CHROME_P23.md](SHELL_CHROME_P23.md) · P22 merge: [SHELL_CHROME_P22_MERGE.md](SHELL_CHROME_P22_MERGE.md)

## Yığın (alt → üst)

```text
#717 S124 html data-chrome-side-panel-open (persist v39)
#718 S125 tur: open flag üç panelde
#719 S126 P23 merge kapısı (bu belge) · main merge #720
```

**Merge PR:** `cursor/shell-chrome-p23-merge-7ba5` → `main` (**#720**).

**Tepede ürün diff:** `cursor/shell-chrome-p23-s125-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p23-s125-7ba5`, `cursor/shell-chrome-p23-merge-7ba5`, `cursor/shell-chrome-p23-s126-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p23-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p23-s124` … `s125`.

## `main` merge sırası (özet)

1. Chrome P22 merge (#715)
2. Chrome P23 `#717`–`#719` · main **#720**

Sonrası: kabuk P24 planı.
