# ADR-021: DMA-BUF metadata — Tauri OSR stage

## Durum

Kabul — IPC + UI spike.

## Karar

1. `LERTIVAINT_OSR_DMABUF=1` ve tam çözünürlük OSR (shm veya fd) aktifken renderer `NavigationCommitted.osr_dma_buf_hint` doldurur.
2. Hint: `dmabuf:abgr8888:{w}x{h}:fourcc=0x…:pending` (`lertiva_core::osr_dmabuf`).
3. Tauri `NavigateView.render.osr_dma_buf_hint`; UI render şeridi + OSR caption’da gösterilir.
4. **Henüz yok:** DRM PRIME fd import, wgpu/WebGPU texture — sonraki faz.

## Sonraki

Bkz. ADR-022 (memfd PRIME staging); ardından GPU texture import.
