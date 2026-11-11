# ADR-023: OSR wgpu texture upload

## Durum

Kabul — CPU upload spike.

## Karar

1. Crate `lertiva-osr-gpu`: `upload_bgra` → wgpu `Bgra8Unorm` texture (`write_texture`).
2. `LERTIVAINT_OSR_GPU=1` → Tauri `stage_osr_gpu_texture` (shm yolu okur).
3. UI tam çözünürlük + DMA-BUF staging sonrası dener; yoksa log’da skip.
4. DMA-BUF fd doğrudan import değil; önce CPU yolu. External memory sonraki faz.

## Sonraki

Vulkan/DRM external memory from memfd; persist texture across frames.
