# Chrome P5 (S43–S50) → main merge hattı

Plan: [SHELL_CHROME_P5.md](SHELL_CHROME_P5.md) · P4 merge: [SHELL_CHROME_P4_MERGE.md](SHELL_CHROME_P4_MERGE.md)

## Yığın (alt → üst)

```text
#617 S43 Ctrl+Shift+J aktif indirme (persist v32)
#618 S44 Ctrl+F sayfada bul (v33)
#619 S45 Ctrl+L omnibox (v34)
#620 S46 Ctrl+R yenile (v35)
#621 S47 Ctrl+W sekme kapat (v36)
#622 S48 Ctrl+←/→ gezinme (v37)
#623 S49 Ctrl+zoom (v38)
#624 S50 Ctrl+Shift+T/P/G (v39)
#625 S51 P5 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p5-merge-7ba5` → `main` (P5 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p5-s50-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p5-s50-7ba5`, `cursor/shell-chrome-p5-merge-7ba5`, `cursor/shell-chrome-p5-s51-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p5-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p5-s43` … `s50`.

## `main` merge sırası (özet)

1. Chrome P4 merge (#610–#616)
2. Chrome P5 `#617`–`#625` (bu PR yığını)

Sonrası: kabuk P6 / motor derinliği ayrı plan; kabuk P5 (S43–S50) tamamlanmış kabul edilir.
