# ADR-059: Faz 18 — CEF SCM handoff, vkBindImageMemory2, presign jitter

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_CEF_FD_PRIME_SCM=1` + `CEF_REAL_DMABUF_FD` → `send_cef_prime_fd` + `cef_scm_rights_handoff_status`.
2. `LERTIVAINT_VULKAN_BIND_IMAGE_MEMORY2=1` → `vk_bind_image_memory2_spike` GPU stage.
3. `LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER=1` + optional `JITTER_MS` → deterministik jitter on backoff.

## Sonraki

Cross-process dma-buf SCM validation; real `vkBindImageMemory2` call; random jitter + max cap.
