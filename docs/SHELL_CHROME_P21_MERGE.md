# Chrome P21 (S118–S119) → main merge hattı

Plan: [SHELL_CHROME_P21.md](SHELL_CHROME_P21.md) · P20 merge: [SHELL_CHROME_P20_MERGE.md](SHELL_CHROME_P20_MERGE.md)

## Yığın (alt → üst)

```text
#708 S118 modal Tab tuzağı + site izinleri Tab (persist v39)
#709 S119 tur: site izinleri Shift+Tab
#710 S120 P21 merge kapısı (bu belge) · main merge #711
```

**Merge PR:** `cursor/shell-chrome-p21-merge-7ba5` → `main` (**#711**).

**Tepede ürün diff:** `cursor/shell-chrome-p21-s119-7ba5` (persist v39).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p21-s119-7ba5`, `cursor/shell-chrome-p21-merge-7ba5`, `cursor/shell-chrome-p21-s120-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p21-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p21-s118` … `s119`.

## `main` merge sırası (özet)

1. Chrome P20 merge (#707)
2. Chrome P21 `#708`–`#710` (bu PR yığını) · main **#711**

Sonrası: kabuk P22 planı; kabuk P21 (S118–S119) tamamlanmış kabul edilir.
