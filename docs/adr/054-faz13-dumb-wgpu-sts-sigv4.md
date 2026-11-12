# ADR-054: Faz 13 — dumb buffer ioctl, external texture create, SigV4 AssumeRole

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_KMS_DUMB_BUFFER_IOCTL=1` → `DRM_IOCTL_MODE_CREATE_DUMB` probe on render node → `dumb_buffer_ioctl_status`.
2. `LERTIVAINT_WGPU_EXTERNAL_TEXTURE_CREATE=1` + API/bind/exporter → `external_texture_create` + `wgpu_external_texture_create_spike`.
3. `LERTIVAINT_STS_SIGV4_ASSUME_ROLE=1` + AWS credentials → SigV4-signed STS AssumeRole POST.

## Sonraki

PRIME fd from dumb buffer; wgpu real `create_external_texture`; credential refresh loop.
