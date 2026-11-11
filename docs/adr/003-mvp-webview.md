# ADR-003: Faz 2 MVP — Tauri WebView, CEF sonrası

**Durum:** Kabul edildi  
**Tarih:** 2026-11-11

## Karar

Faz 2 kullanıcı demosu **Tauri 2 + sistem WebView** ile yapılır. **CEF spike** dokümantasyon ve `third_party/` hazırlığı ile sınırlıdır; binary bu fazda repoda yok.

## Gerekçe

- Global uyumluluk için CEF büyük binary + özel CI; Cloud Agent ortamında her platformda derlenemez.
- Kabuk (sekmeler, omnibox, policy) `lertiva-shell` ile test edilir; motor değişince kabuk kalır.

## Risk (bilinçli)

- Tek WebView süreci; **site-per-process yok**. Bkz. `docs/threat-models/v1-mvp-desktop.md`.

## Sonraki adım

Faz 2.5+: CEF `third_party/cef`, `lertiva-bridge` crate, renderer ayrı süreç.
