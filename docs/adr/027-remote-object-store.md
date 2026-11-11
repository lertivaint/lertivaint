# ADR-027: Uzak Arc / Zip object store

## Durum

Kabul — HTTP object GET.

## Karar

1. `LERTIVAINT_OBJECT_STORE_URL` — object kökü; `GET {base}/{key}` ham bytes.
2. `lertiva_bridge::object_store_get` — isteğe `LERTIVAINT_SERVICE_TOKEN` Bearer (ADR-017 uyumu).
3. Arc: `arc/graph.json` (veya route dosyası); Zip: arşiv yolu (`demo.zip`).
4. Preview JSON `source: "object_store"`; yoksa `LERTIVAINT_DATA_ROOT` dosya yolu.

## Sonraki

Path-style `s3://` + etag cache (ADR-047); S3 presign, çok bölgeli replika.
