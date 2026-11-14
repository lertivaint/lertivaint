# Chrome P25 (S130–S131) → main merge hattı

Plan: [SHELL_CHROME_P25.md](SHELL_CHROME_P25.md) · P24 merge: **#724**

## Yığın (alt → üst)

```text
#725 S130 bookmark-bar inert (persist v39)
#726 S131 tur: bookmark-bar inert üç panelde
#727 S132 P25 merge kapısı (bu belge) · main merge #728
```

**Merge PR:** `cursor/shell-chrome-p25-merge-7ba5` → `main` (**#728**).

**Tepede ürün diff:** `cursor/shell-chrome-p25-s131-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p25-s131-7ba5`, `cursor/shell-chrome-p25-merge-7ba5`, `cursor/shell-chrome-p25-s132-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p25-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p25-s130` … `s131`.

## `main` merge sırası (özet)

1. Chrome P24 merge (**#724**)
2. Chrome P25 stack · main **#728**

Sonrası: kabuk P26 planı (download-shelf inert).