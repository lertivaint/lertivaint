# ADR-053: Faz 12 — KMS export, external texture API, live STS

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_KMS_DMABUF_EXPORT=1` → DRM render node probe + `kms_export_status`.
2. `LERTIVAINT_WGPU_EXTERNAL_TEXTURE_API=1` + KMS/exporter → `external_texture_api` metadata.
3. `LERTIVAINT_STS_ASSUME_ROLE_LIVE=1` → POST AssumeRole (LocalStack endpoint) + XML credentials parse.

## Sonraki

`DRM_IOCTL_MODE_CREATE_DUMB` + prime fd; wgpu external texture create; SigV4 AssumeRole on AWS.
