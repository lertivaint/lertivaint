# Chrome P3 (S28–S35) → main merge hattı

Plan: [SHELL_CHROME_P3.md](SHELL_CHROME_P3.md) · P2 merge: [SHELL_CHROME_P2_MERGE.md](SHELL_CHROME_P2_MERGE.md)

## Yığın (alt → üst)

```text
#601 S28 Ctrl+J indirme rafı (persist v19)
#602 S29 indirmeyi aç (v20)
#603 S30 klasörde göster (v21)
#604 S31 yol kopyala (v22)
#605 S32 Ctrl+H geçmiş kısayolu (v23)
#606 S33 tamamlananları temizle (v24)
#607 S34 başarısızları temizle (v25)
#608 S35 Ctrl+Shift+E izinler (v26)
#609 S36 P3 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p3-merge-7ba5` → `main` (P3 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p3-s35-7ba5` (persist v26).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p3-s35-7ba5`, `cursor/shell-chrome-p3-merge-7ba5`, `cursor/shell-chrome-p3-s36-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p3-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p3-s28` … `s35` + `verify-b2-shell-e2e.mjs`.

## `main` merge sırası (özet)

1. Kabuk ürün P2 merge (S21–S27)
2. Chrome P3 `#601`–`#609` (bu PR yığını)

Sonrası: P4 / motor derinliği ayrı plan; kabuk P3 (S28–S35) tamamlanmış kabul edilir.
