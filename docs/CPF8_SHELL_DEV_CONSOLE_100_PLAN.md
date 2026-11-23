# CPF-8 SC — Geliştirici konsolu (fluidity diag) %100

Rakip UX bandı: **~35–45%** (tek «Geliştirici konsolu» = kabuk WebView; sayfa DevTools ile karışık) → **%100** (ayrı etiketli çift giriş).

| Faz | Kontrat | Çıktı |
|-----|---------|--------|
| SC-0 | `cpf8-sc-shell-dev-console-100-v1` | Rubrik + fixture |
| SC-1 | `shell-fluidity-diag-page-devtools` | Sayfa DevTools dock (CEF) |
| SC-2 | `shell-fluidity-diag-shell-inspector` | Kabuk WebView inspector (salt okunur) |

Yönlendirme: `shell-dev-console-routing.js` · verify: `verify-cpf8-sc0-shell-dev-console.mjs` (zincir: `sec0` → `sc0`).