# ADR-007: CEF FFI spike (dlopen)

**Durum:** Kabul edildi (spike)  
**Tarih:** 2026-11-11

## Karar

- Feature `cef-ffi` → `libloading` ile `cef_api_hash` probesi; tam embed yok.
- Varsayılan: mock paint; `LERTIVAINT_PAINT_BACKEND=cef` isteğe bağlı.
- IPC `navigation_committed` alanları: `paint_backend`, `cef_api_hash`.

## Gerekçe

Binary repoda yok; link-time bağımlılık CI’ı kırar. dlopen + tek sembol gerçek kütüphaneyi doğrular.

## Sonraki

`CefClient`, OSR texture, browser process entegrasyonu.
