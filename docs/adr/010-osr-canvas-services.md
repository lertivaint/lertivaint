# ADR-010: OSR BGRA önizleme + üretim servisleri

**Durum:** Kabul edildi  
**Tarih:** 2026-11-11

## Karar

1. Renderer mock OSR üretir: 160×120 BGRA, base64 IPC (`osr_preview_*`).
2. Tauri canvas BGRA çizer; iframe gizlenir (web + subprocess varken).
3. Zip/Arc/Page: `LERTIVAINT_*_SERVICE_URL` varsa HTTP, yoksa dosya.

Gerçek CEF OSR aynı alanları doldurur; mock gradient yerine paint buffer.
