# CEF + `explorer-renderer` süreç modeli

## Sıra (stack #21 → #24 → sonrası)

1. Mock/integration HTTP ve OSR IPC altyapısı merge.
2. `cef-embed` + yerel shim build.
3. Tauri OSR stage (ADR-013).

## `cef-embed` renderer süreci

- `explorer-renderer` **browser süreci** olmalı: `cef_subprocess_early_exit_if_needed` + `lertiva_cef_osr_init2`.
- Alt süreçler: `cef_subprocess_helper` (`LERTIVAINT_CEF_SUBPROCESS_PATH`) — ADR-014.
- `LD_LIBRARY_PATH` = `third_party/cef/Release`.

## OSR önizleme boyutu

```bash
export LERTIVAINT_OSR_PREVIEW_WIDTH=320
export LERTIVAINT_OSR_PREVIEW_HEIGHT=240
```

Tauri başlığında mantıksal çerçeve boyutu ayrı gösterilir (`frame_width` × `frame_height`).

## Tam çözünürlük (shm)

```bash
export LERTIVAINT_OSR_SHM=1
# opsiyonel: LERTIVAINT_OSR_SHM_DIR=/dev/shm
```

Renderer + masaüstü aynı host’ta çalışmalıdır (ADR-015).

## Tam çözünürlük (memfd fd — Linux)

```bash
export LERTIVAINT_OSR_FD=1
# opsiyonel: LERTIVAINT_OSR_FD_SOCK=$XDG_RUNTIME_DIR/lertivaint-osr-fd.sock
# varsayılan memfd+SCM_RIGHTS; stream yedek: LERTIVAINT_OSR_FD_MEMFD=0
```

Renderer dosya shm yerine memfd gönderir; browser Tauri için shm path üretir (ADR-016, ADR-018).

## DMA-BUF staging (metadata)

```bash
export LERTIVAINT_OSR_DMABUF=1
# tam çözünürlük için ayrıca LERTIVAINT_OSR_SHM=1 veya LERTIVAINT_OSR_FD=1
```

Masaüstü render şeridinde GPU staging hint görünür; tam çözünürlükten sonra `stage_osr_dmabuf` memfd PRIME fd üretir (ADR-022). `LERTIVAINT_OSR_GPU=1` ile wgpu upload (ADR-023); `LERTIVAINT_OSR_GPU_MEMFD=1` ile memfd mmap yolu (ADR-024). `LERTIVAINT_OSR_DMABUF_ZERO_COPY=1` capability + CPU fallback (ADR-026).
