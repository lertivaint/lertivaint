# Chrome P20 (S115–S116) → main merge hattı

Plan: [SHELL_CHROME_P20.md](SHELL_CHROME_P20.md) · P19 merge: [SHELL_CHROME_P19_MERGE.md](SHELL_CHROME_P19_MERGE.md)

## Yığın (alt → üst)

```text
#704 S115 Tab odak tuzağı (persist v39)
#705 S116 tur: Shift+Tab ayarlar
#706 S117 P20 merge kapısı (bu belge) · main merge #707
```

**Merge PR:** `cursor/shell-chrome-p20-merge-7ba5` → `main` (**#707**).

**Tepede ürün diff:** `cursor/shell-chrome-p20-s116-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p20-s116-7ba5`, `cursor/shell-chrome-p20-merge-7ba5`, `cursor/shell-chrome-p20-s117-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p20-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p20-s115` … `s116`.

## `main` merge sırası (özet)

1. Chrome P19 merge (#703)
2. Chrome P20 `#704`–`#706` (bu PR yığını) · main **#707**

Sonrası: kabuk P21 planı; kabuk P20 (S115–S116) tamamlanmış kabul edilir.
