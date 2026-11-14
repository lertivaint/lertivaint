# Chrome P8 (S70–S74) → main merge hattı

Plan: [SHELL_CHROME_P8.md](SHELL_CHROME_P8.md) · P7 merge: [SHELL_CHROME_P7_MERGE.md](SHELL_CHROME_P7_MERGE.md)

## Yığın (alt → üst)

```text
#647 S70 ayarlarda kısayol grubu (persist v39)
#648 S71 Alt+Home onay kutusu grupta
#649 S72 indirme ayarları fieldset
#650 S73 profil + başlangıç fieldset
#651 S74 görünüm fieldset
#652 S75 P8 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p8-merge-7ba5` → `main` (P8 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p8-s74-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p8-s74-7ba5`, `cursor/shell-chrome-p8-merge-7ba5`, `cursor/shell-chrome-p8-s75-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p8-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p8-s70` … `s74`.

## `main` merge sırası (özet)

1. Chrome P7 merge (#645–#646)
2. Chrome P8 `#647`–`#652` (bu PR yığını)

Sonrası: kabuk P9 / motor derinliği ayrı plan; kabuk P8 (S70–S74) tamamlanmış kabul edilir.
