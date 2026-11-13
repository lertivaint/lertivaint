# Chrome P11 (S87–S89) → main merge hattı

Plan: [SHELL_CHROME_P11.md](SHELL_CHROME_P11.md) · P10 merge: [SHELL_CHROME_P10_MERGE.md](SHELL_CHROME_P10_MERGE.md)

## Yığın (alt → üst)

```text
#667 S87 panel açılış Kapat odak (persist v39)
#668 S88 panel kapanış toggle odak
#669 S89 tur: site izinleri + ayarlar odak
#671 S90 P11 merge kapısı (bu belge) · main merge #670
```

**Merge PR:** `cursor/shell-chrome-p11-merge-7ba5` → `main` (**#670**).

**Tepede ürün diff:** `cursor/shell-chrome-p11-s89-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p11-s89-7ba5`, `cursor/shell-chrome-p11-merge-7ba5`, `cursor/shell-chrome-p11-s90-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p11-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p11-s87` … `s89`.

## `main` merge sırası (özet)

1. Chrome P10 merge (#665–#666)
2. Chrome P11 `#667`–`#671` (bu PR yığını) · main **#670**

Sonrası: kabuk P12 / motor derinliği ayrı plan; kabuk P11 (S87–S89) tamamlanmış kabul edilir.
