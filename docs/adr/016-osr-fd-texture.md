# ADR-016: OSR cross-process memfd + SCM_RIGHTS

## Durum

Kabul — Linux spike.

## Karar

1. `LERTIVAINT_OSR_FD=1` — renderer tam BGRA’yı meta (tab/width/height) + LVOS payload olarak Unix stream socket ile gönderir (dosya tabanlı shm IPC’sinden bağımsız kanal).
2. Browser (`RendererHost`) dinleyici açar; kabul sonrası LVOS payload’ı okuyup mevcut `osr_shm::write_bgra` ile materialize eder (Tauri `read_osr_shm` değişmeden).
3. IPC: `osr_full_fd_sent: bool`; `LERTIVAINT_OSR_FD_SOCK` (varsayılan `$XDG_RUNTIME_DIR/lertivaint-osr-fd-{pid}.sock`).
4. FD modu aktifken dosya shm yazımı atlanır; FD başarısızsa `LERTIVAINT_OSR_SHM=1` yedek kalabilir.

## Sonraki

`SCM_RIGHTS` / memfd duplicate, DMA-BUF / GPU texture handle.
