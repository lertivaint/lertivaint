# Chrome P15 (S100–S101) → main merge hattı

Plan: [SHELL_CHROME_P15.md](SHELL_CHROME_P15.md) · P14 merge: [SHELL_CHROME_P14_MERGE.md](SHELL_CHROME_P14_MERGE.md)

## Yığın (alt → üst)

```text
#684 S100 initChromeSidePanelA11y (persist v39)
#685 S101 tur: üç toggle/panel başlangıç ARIA
#686 S102 P15 merge kapısı (bu belge) · main merge #687
```

**Merge PR:** `cursor/shell-chrome-p15-merge-7ba5` → `main` (**#687**).

**Tepede ürün diff:** `cursor/shell-chrome-p15-s101-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p15-s101-7ba5`, `cursor/shell-chrome-p15-merge-7ba5`, `cursor/shell-chrome-p15-s102-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p15-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p15-s100` … `s101`.

## `main` merge sırası (özet)

1. Chrome P14 merge (#682–#683)
2. Chrome P15 `#684`–`#686` (bu PR yığını) · main **#687**

Sonrası: kabuk P16 / motor derinliği ayrı plan; kabuk P15 (S100–S101) tamamlanmış kabul edilir.
