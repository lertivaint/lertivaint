# Chrome P17 (S106–S107) → main merge hattı

Plan: [SHELL_CHROME_P17.md](SHELL_CHROME_P17.md) · P16 merge: [SHELL_CHROME_P16_MERGE.md](SHELL_CHROME_P16_MERGE.md)

## Yığın (alt → üst)

```text
#692 S106 yan panel aria-labelledby (persist v39)
#693 S107 tur: üç panel labelledby
#694 S108 P17 merge kapısı (bu belge) · main merge #695
```

**Merge PR:** `cursor/shell-chrome-p17-merge-7ba5` → `main` (**#695**).

**Tepede ürün diff:** `cursor/shell-chrome-p17-s107-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p17-s107-7ba5`, `cursor/shell-chrome-p17-merge-7ba5`, `cursor/shell-chrome-p17-s108-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p17-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p17-s106` … `s107`.

## `main` merge sırası (özet)

1. Chrome P16 merge (#691)
2. Chrome P17 `#692`–`#694` (bu PR yığını) · main **#695**

Sonrası: kabuk P18 planı; kabuk P17 (S106–S107) tamamlanmış kabul edilir.
