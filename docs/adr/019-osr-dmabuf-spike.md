# ADR-019: OSR DMA-BUF handle spike

## Durum

Kabul — metadata stub.

## Karar

1. `LERTIVAINT_OSR_DMABUF=1` — ileride CEF/OSR çıktısının `drm_prime_fd` ile taşınması için bayrak.
2. `lertiva-core::osr_dmabuf`: `DRM_FORMAT_ABGR8888` (fourcc `AR24`), `handle_hint(width,height)` log/IPC hazırlığı.
3. Bu PR **fd import etmez**; memfd LVOS yolu (ADR-018) üretim öncesi kanal olarak kalır.

## Sonraki

`zwp_linux_dmabuf` / wgpu texture import, ashmem (Android).
