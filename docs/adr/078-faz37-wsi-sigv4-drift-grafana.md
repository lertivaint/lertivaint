# ADR-078: Faz 37 — WSI surface, audit SigV4 PUT, drift Grafana alert

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_WSI_SURFACE=1` → platform WSI surface spike (`vulkan_wsi_surface_spike`, `stage_osr_gpu_vk_wsi_surface_view`).
2. `put-grafana-audit-sigv4.mjs` + `LERTIVAINT_GRAFANA_AUDIT_SIGV4_PUT` for SigV4 PUT path after JSONL export.
3. `apply-branch-drift-grafana-alert.mjs` + `docs/grafana/branch-drift-alert.example.yaml` after drift detect in `branch-protection-sync`.

## Sonraki

Vulkan swapchain extent spike; audit object GET presign; drift Slack webhook.
