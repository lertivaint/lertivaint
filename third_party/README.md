# Third-party engines

## Faz 2 durumu

MVP **`apps/explorer-desktop`** şimdilik **Tauri + sistem WebView** (Wry) kullanır. Bu, gerçek tarayıcı motoru değil; hızlı kullanıcı demosu içindir.

## Planlanan: Chromium / CEF

| Bileşen | Amaç | Lisans |
|---------|------|--------|
| **CEF** (Chromium Embedded Framework) | Tam HTML/CSS/JS uyumluluğu | BSD-style + `THIRD_PARTY_NOTICES` |

Kurulum (ileride, geliştirici makinesi):

1. CEF binary distribution indir (platforma göre).
2. `third_party/cef/` altına yerleştir (**git’e commit edilmez** — `.gitignore`).
3. `docs/adr/003-mvp-webview.md` geçiş planını izle.

## Yasal

CEF/Chromium eklendiğinde kökte `THIRD_PARTY_NOTICES` güncellenir.
