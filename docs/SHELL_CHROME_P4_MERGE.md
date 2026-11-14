# Chrome P4 (S37–S41) → main merge hattı

Plan: [SHELL_CHROME_P4.md](SHELL_CHROME_P4.md) · P3 merge: [SHELL_CHROME_P3_MERGE.md](SHELL_CHROME_P3_MERGE.md)

## Yığın (alt → üst)

```text
#610 S37 bekleyen indirmeleri temizle (persist v27)
#611 S38 başarısız indirmeyi yeniden dene (v28)
#612 S39 tüm indirmeleri temizle (v29)
#613 S40 Ctrl+, ayarlar kısayolu (v30)
#614 S41 başarısız satır Enter yeniden dene (v31)
#615 S42 P4 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p4-merge-7ba5` → `main` (P4 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p4-s41-7ba5` (persist v31).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p4-s41-7ba5`, `cursor/shell-chrome-p4-merge-7ba5`, `cursor/shell-chrome-p4-s42-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p4-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p4-s37` … `s41`.

## `main` merge sırası (özet)

1. Chrome P3 merge (#601–#609)
2. Chrome P4 `#610`–`#615` (bu PR yığını)

Sonrası: kabuk P5 / motor derinliği ayrı plan; kabuk P4 (S37–S41) tamamlanmış kabul edilir.
