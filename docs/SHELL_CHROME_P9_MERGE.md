# Chrome P9 (S76–S80) → main merge hattı

Plan: [SHELL_CHROME_P9.md](SHELL_CHROME_P9.md) · P8 merge: [SHELL_CHROME_P8_MERGE.md](SHELL_CHROME_P8_MERGE.md)

## Yığın (alt → üst)

```text
#654 S76 kaydet eylemleri fieldset (persist v39)
#655 S77 kaydırılabilir ayarlar gövdesi
#656 S78 fieldset sırası
#657 S79 sabit Kaydet çubuğu
#658 S80 kaydet durum metni
#660 S81 P9 merge kapısı (bu belge) · main merge #659
```

**Merge PR:** `cursor/shell-chrome-p9-merge-7ba5` → `main` (P9 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p9-s80-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p9-s80-7ba5`, `cursor/shell-chrome-p9-merge-7ba5`, `cursor/shell-chrome-p9-s81-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p9-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p9-s76` … `s80`.

## `main` merge sırası (özet)

1. Chrome P8 merge (#652–#653)
2. Chrome P9 `#654`–`#659` (bu PR yığını)

Sonrası: kabuk P10 / motor derinliği ayrı plan; kabuk P9 (S76–S80) tamamlanmış kabul edilir.
