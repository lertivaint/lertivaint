# Kabuk Chrome P0 (S10 sonrası)

**Kaynak öncelik:** merge sonrası günlük sürücü delikleri ([önceki P0 listesi](SHELL_PRODUCT_100.md)).

| Faz | Konu | Durum |
|-----|------|--------|
| **S12** | Kapatılan sekmeyi geri aç (Ctrl+Shift+T, persist v7) | ✓ |
| **S13** | Yer imi klasörü (persist v8, çubuk menüsü) | ✓ |
| **S14** | Geçmiş / izinler UI (persist v9) | ✓ |
| **S15** | P0 merge kapısı + CI | ✓ (bu dal) |

**Merge:** [SHELL_CHROME_P0_MERGE.md](SHELL_CHROME_P0_MERGE.md) · `node scripts/verify-shell-chrome-p0-merge.mjs`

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

## S13 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `BookmarkNode` url/folder ağacı | `bookmarks.rs` |
| 2 | persist v8 `bookmark_nodes` | `s13_bookmark_folder_persist_v8` |
| 3 | Tauri folder + `shell_open_bookmark_by_id` | `explorer-desktop` |
| 4 | Çubukta klasör menüsü | `shell-chrome.js` |
| 5 | `bookmark_folder_stub` yasak | `verify-b2-shell-e2e.mjs` |

```bash
cargo test -p lertiva-shell s13_
node scripts/verify-b2-shell-e2e.mjs
```

## S14 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | Geçmiş paneli omnibox kaydından | `browsing_history.rs` |
| 2 | Site izinleri (cookies/js/notifications) | `site_permissions.rs` |
| 3 | persist v9 | `s14_history_and_permissions_persist_v9` |
| 4 | Ctrl+H + 🔒 panel; Tauri komutları | desktop |
| 5 | `browsing_history_stub` / `site_permission_stub` yasak | verify-b2 |

```bash
cargo test -p lertiva-shell s14_
node scripts/verify-b2-shell-e2e.mjs
```

## S15 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `SHELL_CHROME_P0_MERGE.md` yığın #583–#586 | `s15_chrome_p0_merge_docs_and_gate` |
| 2 | `verify-shell-chrome-p0.mjs` modül + s12–s14 | aynı |
| 3 | CI branch sözleşmesi | `verify-shell-chrome-p0-merge.mjs` |
| 4 | B2 zinciri yeşil | `verify-b2-shell-e2e.mjs` |

```bash
node scripts/verify-shell-chrome-p0-merge.mjs
```
