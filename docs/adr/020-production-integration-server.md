# ADR-020: Üretim integration HTTP sunucusu

## Durum

Kabul — file-backed staging/üretim.

## Karar

1. **`integration-production-server`** — Zip/Arc/Page uçları; handler’lar `lertiva-integration-http` crate’inde mock ile paylaşılır.
2. Başlangıç doğrulaması: `LERTIVAINT_DATA_ROOT` dizini mevcut; `LERTIVAINT_INTEGRATION_SERVER_TOKEN` (veya `LERTIVAINT_MOCK_SERVER_TOKEN`) zorunlu.
3. Bind varsayılan `0.0.0.0`; port `LERTIVAINT_PRODUCTION_SERVER_PORT` (9765).
4. **Mock** (`integration-mock-server`) yerel dev: token opsiyonel, bind `127.0.0.1`.

## Sonraki

Ayrı servis URL’leri, ölçeklenebilir Arc graf depoları, managed secrets.
