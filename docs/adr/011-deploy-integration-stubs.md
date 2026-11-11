# ADR-011: Integration stub deploy + CEF OnPaint kancası

## Durum

Kabul — stub deploy şablonları ve OSR ingest API spike.

## Karar

1. **HTTP stub** — `integration-mock-server` için çok aşamalı Docker imajı ve örnek Kubernetes manifest (`deploy/`). Bind `LERTIVAINT_MOCK_SERVER_BIND` (varsayılan `127.0.0.1`, konteynerde `0.0.0.0`).
2. **CEF OSR** — `lertiva-renderer::engine::cef_osr::ingest_on_paint_bgra` tam çözünürlük BGRA → `OSR_PREVIEW_*` ölçeği + mevcut IPC alanları. `cef-dlopen` geçişi `synthetic_paint_from_api_hash` ile test edilir.

## Sonuçlar

- Gerçek Zip/Arc/Page servisleri aynı URL şemasını korur; stub sadece adaptör JSON’u sunar.
- Tam CEF embed hâlâ ayrı iş: mesaj döngüsü, `CefBrowserHost`, gerçek `OnPaint`.
