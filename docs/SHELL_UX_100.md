# Kabuk UX — ürün %100 (B2)

## E2E smoke (headless / Rust)

| Adım | Doğrulama |
|------|-----------|
| Omnibox → HTTPS | `b2_navigation_smoke` test |
| Yeni sekme + kapat | aynı test |
| Aktif sekme yenile | `refresh_active` meta temiz |

```bash
cargo test -p lertiva-shell b2_
node scripts/verify-b2-shell-e2e.mjs
node scripts/verify-shell-product-s10.mjs
```

## Sekme kalıcılığı

- **S2:** JSON sürüm `2` — sekme zoom + geri/ileri yığını; v1 dosyaları geriye uyumlu
- **S5:** JSON sürüm `3` — `tab_groups` + sekme `group_id`; v1/v2 geriye uyumlu
- **Varsayılan:** açık (`LERTIVAINT_SHELL_STATE` veya platform yolu)
  - Linux: `$XDG_CONFIG_HOME/lertivaint/shell-state.json` (yoksa `~/.config/...`)
  - macOS: `~/Library/Application Support/lertivaint/shell-state.json`
  - Windows: `%APPDATA%\lertivaint\shell-state.json`
- **Kapat:** `LERTIVAINT_SHELL_PERSIST=off`

## Yer imleri (S1)

- Çubuk = `ShellState::bookmarks` (stub yok); `docs/SHELL_PRODUCT_100.md`
- Sil: çip üzerindeki × · Yeniden ad: Shift+tık (prompt)

## a11y / klavye (checklist)

- [x] `skip-link`, `role="tablist"`, `:focus-visible` — `verify-e2-shell`
- [x] axe smoke — `run-axe-smoke.mjs`
- [x] Tam klavye-only tur — B2.1 (`e2e/shell-keyboard-tour.spec.mjs`)
