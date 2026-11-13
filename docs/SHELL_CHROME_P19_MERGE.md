# Chrome P19 (S112–S113) → main merge hattı

Plan: [SHELL_CHROME_P19.md](SHELL_CHROME_P19.md) · P18 merge: [SHELL_CHROME_P18_MERGE.md](SHELL_CHROME_P18_MERGE.md)

## Yığın (alt → üst)

```text
#700 S112 yan panel inert arka plan (persist v39)
#701 S113 tur: inert üç panel
#702 S114 P19 merge kapısı (bu belge) · main merge #703
```

**Merge PR:** `cursor/shell-chrome-p19-merge-7ba5` → `main` (**#703**).

**Tepede ürün diff:** `cursor/shell-chrome-p19-s113-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p19-s113-7ba5`, `cursor/shell-chrome-p19-merge-7ba5`, `cursor/shell-chrome-p19-s114-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p19-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p19-s112` … `s113`.

## `main` merge sırası (özet)

1. Chrome P18 merge (#698)
2. Chrome P19 `#700`–`#702` (bu PR yığını) · main **#703**

Sonrası: kabuk P20 planı; kabuk P19 (S112–S113) tamamlanmış kabul edilir.
