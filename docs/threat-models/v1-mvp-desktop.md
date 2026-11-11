# Threat model v1 — MVP masaüstü (Tauri)

**Kapsam:** Faz 2 `explorer-desktop`

## Farklar (v0’a göre)

| v0 hedefi | Faz 2 gerçek |
|-----------|--------------|
| Ayrı renderer süreç | ❌ Sistem WebView, tek süreç |
| Site izolasyonu | ❌ iframe sandbox yalnızca UI mock |

## Kullanıcıya açık riskler

- Kötü niyetli sayfa, uygulama ile aynı WebView stack’te çalışabilir (platforma bağlı).
- Üretim öncesi **CEF + süreç modeli** (Faz 3) gerekir.

## Mitigasyon (Faz 2)

- Üst düzey HTTP navigasyonu `lertiva-shell` + policy ile kısıtlanabilir (strict HTTP blok).
- Yalnızca HTTPS omnibox normalizasyonu varsayılan.
