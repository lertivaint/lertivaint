# Chrome P2 (S21–S26) → main merge hattı

Plan: [SHELL_CHROME_P2.md](SHELL_CHROME_P2.md) · P1 merge: [SHELL_CHROME_P1_MERGE.md](SHELL_CHROME_P1_MERGE.md)

## Yığın (alt → üst)

```text
#592 S20 Chrome P1 merge
#593 S21 varsayılan zoom (persist v13)
#595 S22 site zoom hafızası (v14)
#596 S23 ana sayfa düğmesi (v15)
#597 S24 site zoom temizleme (v16)
#598 S25 indirme kayıt yeri (v17)
#599 S26 Alt+Home (v18)
#600 S27 P2 merge kapısı (bu belge)
```

**Merge PR:** `cursor/shell-chrome-p2-merge-7ba5` → `main` (P2 yığını tamamlandıktan sonra).

**Tepede ürün diff:** `cursor/shell-chrome-p2-s26-7ba5` (persist v18).

## CI tetikleyicileri

PR hedefleri: `cursor/shell-chrome-p2-s26-7ba5`, `cursor/shell-chrome-p2-merge-7ba5`, `cursor/shell-chrome-p2-s27-7ba5` — `check` / `rust` / `web-compat` / `rust-matrix`.

## Yerel kapı

```bash
node scripts/verify-shell-chrome-p2-merge.mjs
```

Çağrı zinciri: `verify-shell-chrome-p2-s21` … `s26` + `verify-b2-shell-e2e.mjs`.

## `main` merge sırası (özet)

1. Ürün hattı `#582` (S0–S10)
2. Chrome P0 `#583`–`#587`
3. Chrome P1 `#588`–`#592`
4. Chrome P2 `#593`–`#600` (bu PR)

Sonrası: P3 / motor derinliği ayrı plan; kabuk P2 (S21–S26) tamamlanmış kabul edilir.
