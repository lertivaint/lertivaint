# Kabuk Chrome P0 (S10 sonrası)

**Kaynak öncelik:** merge sonrası günlük sürücü delikleri ([önceki P0 listesi](SHELL_PRODUCT_100.md)).

| Faz | Konu | Durum |
|-----|------|--------|
| **S12** | Kapatılan sekmeyi geri aç (Ctrl+Shift+T, persist v7) | ✓ (bu dal) |
| S13 | Yer imi klasörü (plan) | — |
| S14 | Geçmiş / izinler UI (plan) | — |

## S12 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `close_tab` → LIFO yığın (max 12) | `s12_reopen_closed_tab_persist` |
| 2 | `reopen_closed_tab` yeni id + aktif | aynı |
| 3 | `shell-state.json` sürüm **7** | persist roundtrip |
| 4 | Tauri `shell_reopen_closed_tab`; Ctrl+Shift+T | `explorer-desktop` |
| 5 | `closed_tab_reopen_stub` yasak | `verify-b2-shell-e2e.mjs` |

```bash
cargo test -p lertiva-shell s12_
node scripts/verify-b2-shell-e2e.mjs
```
