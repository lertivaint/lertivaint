# ADR-089: Faz 48 — Compositor layer, audit bucket policy, drift Dynatrace

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER=1` → compositor overlay spike (`vulkan_present_compositor_layer_spike`, `stage_osr_gpu_vk_present_compositor_layer_view`).
2. `apply-grafana-audit-bucket-policy-lock.mjs` + `LERTIVAINT_GRAFANA_AUDIT_BUCKET_POLICY_LOCK` for deny-delete bucket policy on audit prefix.
3. `bridge-branch-drift-dynatrace-events.mjs` + `DYNATRACE_API_TOKEN` / `DYNATRACE_ENV_URL` in `branch-protection-sync`.

## Sonraki

Vulkan present HDR metadata; audit encryption default; drift Sumo Logic events.
