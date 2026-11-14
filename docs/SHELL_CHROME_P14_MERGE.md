# Chrome P14 (S97–S98) → main merge hattı

Plan: [SHELL_CHROME_P14.md](SHELL_CHROME_P14.md) · P13 merge: [SHELL_CHROME_P13_MERGE.md](SHELL_CHROME_P13_MERGE.md)

## Yığın (alt → üst)

```text
#680 S97 birleşik ARIA senkronu (persist v39)
#681 S98 tur: site izinleri + ayarlar a11y
#682 S99 P14 merge kapısı (bu belge) · main merge #683
```

**Merge PR:** `cursor/shell-chrome-p14-merge-7ba5` → `main` (**#683**).

**Tepede ürün diff:** `cursor/shell-chrome-p14-s98-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p14-s98-7ba5`, `cursor/shell-chrome-p14-merge-7ba5`, `cursor/shell-chrome-p14-s99-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p14-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p14-s97` … `s98`.

## `main` merge sırası (özet)

1. Chrome P13 merge (#678–#679)
2. Chrome P14 `#680`–`#682` (bu PR yığını) · main **#683**

Sonrası: kabuk P15 / motor derinliği ayrı plan; kabuk P14 (S97–S98) tamamlanmış kabul edilir.
