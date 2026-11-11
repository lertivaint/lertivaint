# ADR-018: OSR memfd + SCM_RIGHTS (Linux)

## Durum

Kabul — dev spike.

## Karar

1. `LERTIVAINT_OSR_FD=1` ile varsayılan taşıma: meta (tab/width/height) + **memfd** üzerinde LVOS, Unix socket ile `SCM_RIGHTS`.
2. `LERTIVAINT_OSR_FD_MEMFD=0` → ADR-016 phase-1 length-prefixed stream (geriye uyum testleri).
3. Browser dinleyici mmap okur, `osr_shm::write_bgra` ile materialize; Tauri `read_osr_shm` değişmez.
4. Kod: `lertiva-core::osr_fd_memfd`, `libc::memfd_create` + `sendmsg`/`recvmsg`.

## Sonraki

DRM PRIME / DMA-BUF fd (`LERTIVAINT_OSR_DMABUF`, ADR-019); Tauri/GPU import.
