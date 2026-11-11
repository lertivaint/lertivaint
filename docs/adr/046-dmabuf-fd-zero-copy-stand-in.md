# ADR-046: DMA-BUF fd zero-copy stand-in

## Durum

Kabul — memfd PRIME fd; gerçek CEF fd sonraki.

## Karar

`LERTIVAINT_OSR_DMABUF_ZERO_COPY=1` + `LERTIVAINT_OSR_DMABUF_FD=1` → `prime_fd_zero_copy_stand_in`, GPU `zero_copy: true`, import path `drm_prime_memfd_fd_stand_in`.

## Sonraki

CEF `OnAcceleratedPaint` dma-buf fd → wgpu `ExternalImageDescriptor`.
