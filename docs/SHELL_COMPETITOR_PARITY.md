# Kabuk — rakip olgunluğu (C2)

Chrome/Firefox günlük sürücü **alt kümesi**; ölçek C %100.

| Özellik | Durum | Kod |
|---------|-------|-----|
| Omnibox → HTTPS | ✓ | `navigate_active` |
| Çoklu sekme | ✓ | `new_tab` / `close_tab` |
| Sekme kalıcılığı | ✓ | `persist_if_enabled` |
| Geri / ileri | ✓ | `go_back_active` / `go_forward_active` |
| Yer imi çubuğu (stub) | ✓ | `bookmark_bar_stub_status` |
| Yenile | ✓ | `refresh_active` |
| a11y tablist | ✓ | `verify-e2-shell` |
| Klavye `:focus-visible` | ✓ | `verify-e2-shell` |

**Kapanış:** `cargo test -p lertiva-shell c2_shell_competitor_gate` + `verify-c2-shell-competitor.mjs`
