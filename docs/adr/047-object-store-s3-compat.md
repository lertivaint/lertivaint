# ADR-047: S3-compat object store client

## Durum

Kabul.

## Karar

1. `LERTIVAINT_OBJECT_STORE_S3_COMPAT=1` + `s3://bucket` → `LERTIVAINT_S3_ENDPOINT/bucket/{key}`.
2. Etag cache + `If-None-Match` (304) in `object_store_get`.
3. SigV4 / MinIO yazma yok — salt okuma.

## Sonraki

SigV4 presign üretimi (şablon spike: ADR-048); çok bölgeli replika.
