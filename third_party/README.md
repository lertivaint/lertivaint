# Third-party engines

## Faz 2 durumu

MVP **`apps/explorer-desktop`** şimdilik **Tauri + sistem WebView** (Wry) kullanır. Bu, gerçek tarayıcı motoru değil; hızlı kullanıcı demosu içindir.

## Planlanan: Chromium / CEF

| Bileşen | Amaç | Lisans |
|---------|------|--------|
| **CEF** (Chromium Embedded Framework) | Tam HTML/CSS/JS uyumluluğu | BSD-style + `THIRD_PARTY_NOTICES` |

Kurulum (geliştirici makinesi):

1. CEF binary distribution indir (platforma göre).
2. `third_party/cef/` altına yerleştir (**git’e commit edilmez** — `.gitignore`).
3. `node scripts/verify-cef.mjs` ile doğrula.
4. Renderer: `cargo build -p explorer-renderer --features cef-ffi` — ADR-007.
5. OSR embed: `node scripts/build-cef-osr-shim.mjs` + `cef-embed` — ADR-012, `docs/CEF_BUILD.md`.

Ortam: `LERTIVAINT_CEF_ROOT`, `LERTIVAINT_RENDERER_BIN`.

## Yasal

CEF/Chromium eklendiğinde kökte `THIRD_PARTY_NOTICES` güncellenir.
