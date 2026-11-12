# ADR-052: Faz 11 — dma-buf exporter, external texture bind, AssumeRole

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_DMA_BUF_EXPORTER=1` → single-plane exporter metadata on `DmaBufMemfdExport`.
2. `LERTIVAINT_WGPU_EXTERNAL_TEXTURE_BIND=1` + exporter → `wgpu_external_texture_bound_spike`.
3. `LERTIVAINT_STS_ASSUME_ROLE=1` + ARN + mock JSON → otomatik session (live STS sonraki).

## Sonraki

DRM/KMS exporter ioctl, gerçek wgpu `ExternalTexture`, AWS STS AssumeRole HTTP.
