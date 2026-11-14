# Chrome P7 (S56–S68) → main merge hattı

Plan: [SHELL_CHROME_P7.md](SHELL_CHROME_P7.md) · P6 merge: [SHELL_CHROME_P6_MERGE.md](SHELL_CHROME_P6_MERGE.md)

## Yığın (alt → üst)

```text
#632 S56 Ctrl+Shift+E site izinleri turu (persist v39)
#633 S57 Ctrl++/−/0 yakınlaştırma
#634 S58 Ctrl+→ ileri
#635 S59 Alt+Home
#636 S60 Ctrl+H geçmiş
#637 S61 Ctrl+J raf
#638 S62 Ctrl+Shift+J indir
#639 S63 Ctrl+, ayarlar
#640 S64 Ctrl+L omnibox
#641 S65 Ctrl+F bul
#642 S66 Ctrl+R yenile
#643 S67 Ctrl+← geri
#644 S68 Ctrl+Shift+T/P/G akorlar
#645 S69 P7 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p7-merge-7ba5` → `main` (P7 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p7-s68-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p7-s68-7ba5`, `cursor/shell-chrome-p7-merge-7ba5`, `cursor/shell-chrome-p7-s69-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p7-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p7-s56` … `s68`.

## `main` merge sırası (özet)

1. Chrome P6 merge (#627–#631)
2. Chrome P7 `#632`–`#645` (bu PR yığını)

Sonrası: kabuk P8 / motor derinliği ayrı plan; kabuk P7 (S56–S68) tamamlanmış kabul edilir.
