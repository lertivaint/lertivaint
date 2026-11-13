# Chrome P1 (S16–S19) → main merge hattı

Plan: [SHELL_CHROME_P1.md](SHELL_CHROME_P1.md) · P0 merge: [SHELL_CHROME_P0_MERGE.md](SHELL_CHROME_P0_MERGE.md)

## Yığın (alt → üst)

```text
#587 S15 Chrome P0 merge
#588 S16 kabuk ayarları (persist v10)
#589 S17 indirme dizini (v11)
#590 S18 startup (v12)
#591 S19 profiller
#592 S20 P1 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p1-merge-7ba5` → `main` (üstteki P1 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p1-s19-7ba5` (persist v12 + `profiles.json`).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p1-s19-7ba5`, `cursor/shell-chrome-p1-merge-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p1-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p1-s16` … `s19` + `verify-b2-shell-e2e.mjs`.

## `main` merge sırası (özet)

1. Ürün hattı `#582` (S0–S10)
2. Chrome P0 `#583`–`#587`
3. Chrome P1 `#588`–`#592` (bu PR)

Sonrası: P2 / motor derinliği ayrı plan; kabuk P1 tamamlanmış kabul edilir.
