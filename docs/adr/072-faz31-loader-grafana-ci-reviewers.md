# ADR-072: Faz 31 — Loader vkPresentKHR, Grafana CI sync, org reviewers

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_LOADER_PRESENT_KHR=1` → `vulkan_loader_present_khr_spike` + `stage_osr_gpu_vk_loader_present_view`.
2. `check.yml` job `grafana-contact-sync` runs `verify-grafana-contact-sync.mjs`.
3. `org-reviewer-enforcement.md` + `verify-org-environment-reviewer-policy.mjs` in deploy validate.

## Sonraki

dlsym vkQueuePresentKHR on Linux; Grafana contact apply in scheduled workflow; branch protection + environment rules linked in ADR.
