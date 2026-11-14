# Chrome P16 (S103–S104) → main merge hattı

Plan: [SHELL_CHROME_P16.md](SHELL_CHROME_P16.md) · P15 merge: [SHELL_CHROME_P15_MERGE.md](SHELL_CHROME_P15_MERGE.md)

## Yığın (alt → üst)

```text
#688 S103 yan panel dialog rolü (persist v39)
#689 S104 tur: üç panel dialog/region
#690 S105 P16 merge kapısı (bu belge) · main merge #691
```

**Merge PR:** `cursor/shell-chrome-p16-merge-7ba5` → `main` (**#691**).

**Tepede ürün diff:** `cursor/shell-chrome-p16-s104-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p16-s104-7ba5`, `cursor/shell-chrome-p16-merge-7ba5`, `cursor/shell-chrome-p16-s105-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p16-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p16-s103` … `s104`.

## `main` merge sırası (özet)

1. Chrome P15 merge (#687)
2. Chrome P16 `#688`–`#690` (bu PR yığını) · main **#691**

Sonrası: kabuk P17 planı; kabuk P16 (S103–S104) tamamlanmış kabul edilir.
