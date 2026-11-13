# ADR-456: E2 kabuk — gerçek renderer yolu ve sekme modeli

## Durum

Kabul edildi (Program %100 / E2).

## Karar

- Omnibox ve sekme durumu `lertiva-shell` içinde kalır; Tauri `RendererHost::navigate_tab` ile senkronize edilir.
- Web sekmelerinde varsayılan içerik **iframe değil** OSR/renderer çıktısıdır; yalnızca `LERTIVAINT_SHELL_IFRAME_FALLBACK=1` ile iframe önizlemesi açılır.
- Sekme: oluştur, kapat (son sekme hariç), etkinleştir, yenile; UI `shell` anlık görüntüsü ile güncellenir.
- İsteğe bağlı kalıcılık: `LERTIVAINT_SHELL_PERSIST=1` ve `LERTIVAINT_SHELL_STATE` veya XDG `~/.config/lertivaint/shell-state.json`.
- A11y: klavye kısayolları (Ctrl/Cmd+L, R, W), focus-visible, `run-axe-smoke.mjs` CI doğrulaması.

## Doğrulama

`node scripts/verify-e2-shell.mjs`
