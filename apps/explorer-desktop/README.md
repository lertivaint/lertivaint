# Lertivaint Explorer (desktop)

Faz 2 MVP — Tauri kabuk + sistem WebView.

## Geliştirme

```bash
# Linux deps (bir kez)
sudo apt install -y libwebkit2gtk-4.1-dev libayatana-appindicator3-dev librsvg2-dev

cd apps/explorer-desktop/src-tauri
cargo run
```

Omnibox’a `example.com` yazıp **Git** ile yükleyin.

## Mimari

- `lertiva-shell` — tab/omnibox durumu (testli)
- UI — `ui/` (dinamik sekmeler, renderer/OSR; iframe yalnızca `LERTIVAINT_SHELL_IFRAME_FALLBACK=1`)

Motor: bkz. `third_party/README.md`, ADR-003. Ayrı süreç: `apps/explorer-renderer` + `lertiva-bridge` (Faz 2.5).
