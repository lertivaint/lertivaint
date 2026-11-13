# Chrome P18 (S109–S110) → main merge hattı

Plan: [SHELL_CHROME_P18.md](SHELL_CHROME_P18.md) · P17 merge: [SHELL_CHROME_P17_MERGE.md](SHELL_CHROME_P17_MERGE.md)

## Yığın (alt → üst)

```text
#696 S109 yan panel aria-describedby (persist v39)
#697 S110 tur: üç panel describedby
#698 S111 P18 merge kapısı (bu belge) · main merge #699
```

**Merge PR:** `cursor/shell-chrome-p18-merge-7ba5` → `main` (**#699**).

**Tepede ürün diff:** `cursor/shell-chrome-p18-s110-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p18-s110-7ba5`, `cursor/shell-chrome-p18-merge-7ba5`, `cursor/shell-chrome-p18-s111-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p18-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p18-s109` … `s110`.

## `main` merge sırası (özet)

1. Chrome P17 merge (#695)
2. Chrome P18 `#696`–`#698` (bu PR yığını) · main **#699**

Sonrası: kabuk P19 planı; kabuk P18 (S109–S110) tamamlanmış kabul edilir.
