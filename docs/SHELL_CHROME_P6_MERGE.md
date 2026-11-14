# Chrome P6 (S52–S54) → main merge hattı

Plan: [SHELL_CHROME_P6.md](SHELL_CHROME_P6.md) · P5 merge: [SHELL_CHROME_P5_MERGE.md](SHELL_CHROME_P5_MERGE.md)

## Yığın (alt → üst)

```text
#627 S52 klavye turu Ctrl+J/H/Shift+J (persist v39)
#628 S53 tur Ctrl+W / Ctrl+, (v39)
#629 S54 tur chord + kapı testi (v39)
#630 S55 P6 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p6-merge-7ba5` → `main` (P6 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p6-s54-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p6-s54-7ba5`, `cursor/shell-chrome-p6-merge-7ba5`, `cursor/shell-chrome-p6-s55-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p6-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p6-s52` … `s54`.

## `main` merge sırası (özet)

1. Chrome P5 merge (#617–#626)
2. Chrome P6 `#627`–`#630` (bu PR yığını)

Sonrası: kabuk P7 / motor derinliği ayrı plan; kabuk P6 (S52–S54) tamamlanmış kabul edilir.
