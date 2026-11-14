# Chrome P13 (S94–S95) → main merge hattı

Plan: [SHELL_CHROME_P13.md](SHELL_CHROME_P13.md) · P12 merge: [SHELL_CHROME_P12_MERGE.md](SHELL_CHROME_P12_MERGE.md)

## Yığın (alt → üst)

```text
#676 S94 panel aria-hidden senkronu (persist v39)
#677 S95 tur: ayarlar aria-hidden
#678 S96 P13 merge kapısı (bu belge) · main merge #679
```

**Merge PR:** `cursor/shell-chrome-p13-merge-7ba5` → `main` (**#679**).

**Tepede ürün diff:** `cursor/shell-chrome-p13-s95-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p13-s95-7ba5`, `cursor/shell-chrome-p13-merge-7ba5`, `cursor/shell-chrome-p13-s96-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p13-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p13-s94` … `s95`.

## `main` merge sırası (özet)

1. Chrome P12 merge (#674–#675)
2. Chrome P13 `#676`–`#678` (bu PR yığını) · main **#679**

Sonrası: kabuk P14 / motor derinliği ayrı plan; kabuk P13 (S94–S95) tamamlanmış kabul edilir.
