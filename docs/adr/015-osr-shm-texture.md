# ADR-015: OSR tam çözünürlük — POSIX shm

## Durum

Kabul — dev spike.

## Karar

1. `LERTIVAINT_OSR_SHM=1` → renderer tam BGRA’yı `{shm}/lertivaint-osr-{tab_id}.bgra` yazar (header `LVOS`).
2. IPC `osr_full_shm_path: Option<String>`; küçük base64 önizleme korunur.
3. Tauri `read_osr_shm` — yol doğrulaması + canvas tam çözünürlük.

Limit: `LERTIVAINT_OSR_SHM_MAX_BYTES` (varsayılan 16 MiB).

## Sonraki

fd/ashmem veya texture handle; renderer→browser aynı makine varsayımı.
