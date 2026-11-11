# ADR-005: Faz 2.5 — ayrı renderer süreci + CEF hazırlığı

**Durum:** Kabul edildi  
**Tarih:** 2026-11-11

## Karar

1. **`explorer-renderer`** ayrı süreç: stdin/stdout üzerinden ADR-002 JSON satırları.
2. **`lertiva-bridge`** tarayıcı tarafı: site başına subprocess (`ProcessSupervisor` ile uyumlu).
3. **CEF** yalnızca `third_party/cef/` tespiti + dokümantasyon; FFI bu fazda yok.

## Gerekçe

- Tauri WebView tek süreç riski (v1 threat model) — renderer taşıyıcısı ile sınır çizilir.
- Cloud CI CEF binary gerektirmez; entegrasyon testi mock + subprocess ile yeşil kalır.

## Sonraki adım

CEF FFI `lertiva-renderer` içinde `CefEngine` backend; Tauri kabuğu isteğe bağlı `RendererHost` bağlar.
