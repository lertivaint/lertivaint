# ADR-073: Faz 32 — dlsym vkPresentKHR, Grafana schedule, branch protection link

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR=1` → Linux `dlopen`/`dlsym` probe for `vkQueuePresentKHR`, `vulkan_dlsym_present_khr_spike`, Tauri `stage_osr_gpu_vk_dlsym_present_view`.
2. Weekly workflow `.github/workflows/grafana-contact-schedule.yml`: verify + dry-run; optional live apply on `workflow_dispatch`.
3. `branch-protection-environment-link.json` + ADR doc; deploy validate runs `verify-branch-protection-environment-link.mjs`.
4. HTTP: `/v1/status/vulkan-dlsym`, `/v1/status/grafana-contact-schedule`, `/v1/status/branch-protection-link`.

## Sonraki

Real `vkQueuePresentKHR` dispatch with swapchain; Grafana contact apply secrets in org; enforce branch rules via GitHub API spike.
