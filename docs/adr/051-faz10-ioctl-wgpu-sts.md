# ADR-051: Faz 10 — dma-buf ioctl, wgpu bind, STS presign

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_DMA_BUF_IOCTL=1` → `DMA_BUF_IOCTL_SYNC` probe on prime fd; `dma_buf_ioctl_status` (memfd → `ioctl_enotty_not_dma_buf`).
2. `LERTIVAINT_WGPU_TEXTURE_BIND=1` → wgpu bind group on CPU upload path; external import stage reports `texture_bound`.
3. `LERTIVAINT_OBJECT_STORE_STS=1` + `LERTIVAINT_STS_SESSION_JSON`; `IAM_POLICY_STRICT` requires IAM + STS.

## Sonraki

Gerçek dma-buf exporter, wgpu `ExternalTexture` bind, live AssumeRole + credential refresh.
