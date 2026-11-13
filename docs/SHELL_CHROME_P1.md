# Kabuk Chrome P1 (P0 merge sonrası)

**Öncelik:** günlük sürücü ayarları ve davranış (Chrome Settings alt kümesi).

| Faz | Konu | Durum |
|-----|------|--------|
| **S16** | Ana sayfa, arama motoru, yer imi çubuğu (persist v10) | ✓ |
| **S17** | Varsayılan indirme dizini (persist v11) | ✓ |
| **S18** | Startup — oturum vs ana sayfa (persist v12) | ✓ |
| **S19** | Profil / çoklu oturum (`profiles.json`, persist/ profil) | ✓ |
| **S20** | P1 merge kapısı + CI | ✓ (bu dal) |

**Önkoşul:** [SHELL_CHROME_P0_MERGE.md](SHELL_CHROME_P0_MERGE.md) / `cursor/shell-chrome-p0-merge-7ba5`.

## S16 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `ShellSettings` + `resolve_omnibox_input` | `shell_settings.rs` |
| 2 | Boş omnibox → ana sayfa; sorgu → DDG (ayarlı) | `s16_search_query_routes_to_ddg`, `s16_empty_uses_homepage` |
| 3 | persist v10 `shell_settings` | `s16_settings_persist_v10` |
| 4 | Tauri `shell_update_settings`; ⚙ panel | `explorer-desktop` |
| 5 | `shell_settings_stub` yasak | `verify-shell-chrome-p1-s16.mjs` |

```bash
cargo test -p lertiva-shell s16_
node scripts/verify-shell-chrome-p1-s16.mjs
node scripts/verify-b2-shell-e2e.mjs
```

## S17 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `ShellSettings.download_directory` + `resolve_download_directory` | `shell_settings.rs` |
| 2 | Tauri indirme yazımı ayarı kullanır | `shell_download_active_tab` |
| 3 | persist v11 | `s17_download_directory_settings_persist_v11` |
| 4 | Ayarlar paneli alanı | `explorer-desktop` |
| 5 | `download_directory_stub` yasak | `verify-shell-chrome-p1-s17.mjs` |

```bash
cargo test -p lertiva-shell s17_
node scripts/verify-shell-chrome-p1-s17.mjs
```

## S18 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `ShellStartupMode` + `apply_startup_policy` | `shell_settings.rs`, `lib.rs` |
| 2 | `load_persisted_or_default` sonrası uygulanır | `s18_startup_homepage_clears_tabs_on_load` |
| 3 | persist v12 | startup_mode alanı |
| 4 | Ayarlar paneli | `explorer-desktop` |
| 5 | `startup_mode_stub` yasak | `verify-shell-chrome-p1-s18.mjs` |

```bash
cargo test -p lertiva-shell s18_
node scripts/verify-shell-chrome-p1-s18.mjs
```

## S19 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `ShellProfileRegistry` + `profiles.json` | `shell_profiles.rs` |
| 2 | `profiles/{id}/shell-state.json` | `persist_path_for_profile` |
| 3 | Eski `shell-state.json` → `default` migrasyon | `migrate_legacy_state` |
| 4 | Tauri geçiş/yeni profil; ikinci pencere `LERTIVAINT_SHELL_PROFILE` | desktop |
| 5 | `shell_profile_stub` yasak | `verify-shell-chrome-p1-s19.mjs` |

```bash
cargo test -p lertiva-shell s19_
node scripts/verify-shell-chrome-p1-s19.mjs
```

**Çoklu pencere:** aynı makinede ikinci örnek `LERTIVAINT_SHELL_PROFILE=work` ile farklı oturum açar.

## S20 kabul

| # | Kriter | Doğrulama |
|---|--------|-----------|
| 1 | `SHELL_CHROME_P1_MERGE.md` | yığın #588–#592 |
| 2 | CI dalları | `verify-shell-chrome-p1-merge.mjs` |
| 3 | Deploy gate referansı | `MERGE_DEPLOY_GATE.md` |
| 4 | Rust kapı testi | `s20_chrome_p1_merge_docs_and_gate` |

```bash
node scripts/verify-shell-chrome-p1-merge.mjs
```

Merge: [SHELL_CHROME_P1_MERGE.md](SHELL_CHROME_P1_MERGE.md)
