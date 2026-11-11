# ADR-025: Arc / Zip ölçeklenebilir paging

## Durum

Kabul — HTTP + dosya backend.

## Karar

1. Crate `lertiva-integration-store`: `offset` / `limit` (max 256, varsayılan 64).
2. HTTP: `/v1/graph?route=…&offset=&limit=`, `/v1/preview?archive=…&offset=&limit=`.
3. Yanıt JSON `paging`: total, returned, offset, limit.
4. Arc: düğüm sayfası + görünür kenarlar; Zip: arşiv giriş dilimi.

## Sonraki

Uzak object store, cursor token, önbellek.
