# ADR-009: Entegrasyon data root + OSR metadata

**Durum:** Kabul edildi  
**Tarih:** 2026-11-11

## Karar

1. `LERTIVAINT_DATA_ROOT` → `testdata/integrations` (dev).
2. Zip/Arc/Page adaptörleri gerçek dosya okur; yoksa `stub_fallback`.
3. Renderer OSR: `bgra8_stub` checksum IPC ile (texture sonraki faz).

## Güvenlik

`resolve_under_root` — `..` ve root dışı yollar reddedilir.
