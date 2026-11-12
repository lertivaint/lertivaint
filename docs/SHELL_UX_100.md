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
```

## Sekme kalıcılığı

- **Varsayılan:** açık (`~/.config/lertivaint/shell-state.json` veya `LERTIVAINT_SHELL_STATE`)
- **Kapat:** `LERTIVAINT_SHELL_PERSIST=off`

## a11y / klavye (checklist)

- [x] `skip-link`, `role="tablist"`, `:focus-visible` — `verify-e2-shell`
- [x] axe smoke — `run-axe-smoke.mjs`
- [ ] Tam klavye-only tur — B2.1 (manuel veya Playwright)
