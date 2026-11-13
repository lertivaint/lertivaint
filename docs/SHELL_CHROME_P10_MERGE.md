# Chrome P10 (S82–S85) → main merge hattı

Plan: [SHELL_CHROME_P10.md](SHELL_CHROME_P10.md) · P9 merge: [SHELL_CHROME_P9_MERGE.md](SHELL_CHROME_P9_MERGE.md)

## Yığın (alt → üst)

```text
#661 S82 Escape ile ayarları kapat (persist v39)
#662 S83 Escape ile tüm yan paneller
#663 S84 Yan panel Kapat düğmeleri
#664 S85 Ctrl+Enter ile ayarları kaydet
#665 S86 P10 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p10-merge-7ba5` → `main` (P10 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p10-s85-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p10-s85-7ba5`, `cursor/shell-chrome-p10-merge-7ba5`, `cursor/shell-chrome-p10-s86-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p10-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p10-s82` … `s85`.

## `main` merge sırası (özet)

1. Chrome P9 merge (#659–#660)
2. Chrome P10 `#661`–`#665` (bu PR yığını)

Sonrası: kabuk P11 / motor derinliği ayrı plan; kabuk P10 (S82–S85) tamamlanmış kabul edilir.
