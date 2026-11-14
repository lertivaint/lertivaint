# Chrome P22 (S121–S122) → main merge hattı

Plan: [SHELL_CHROME_P22.md](SHELL_CHROME_P22.md) · P21 merge: [SHELL_CHROME_P21_MERGE.md](SHELL_CHROME_P21_MERGE.md)

## Yığın (alt → üst)

```text
#712 S121 inert nav-error/render-status (persist v39)
#714 S122 tur: inert durum bölgeleri
#716 S123 P22 merge kapısı (bu belge) · main merge #715
```

**Merge PR:** `cursor/shell-chrome-p22-merge-7ba5` → `main` (**#715**).

**Tepede ürün diff:** `cursor/shell-chrome-p22-s122-7ba5` (persist v39).

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p22-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p22-s121` … `s122`.

## `main` merge sırası (özet)

1. Chrome P21 merge (#711)
2. Chrome P22 `#712`–`#716` · main **#715**

Sonrası: kabuk P23 planı.
