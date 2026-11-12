# ADR-074: Faz 33 — dispatch vkPresentKHR, Grafana org secrets, branch API

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR=1` → swapchain dispatch outcome after dlsym probe (`vulkan_dispatch_present_khr_spike`, `stage_osr_gpu_vk_dispatch_present_view`).
2. `grafana-org-secrets.manifest.json` + org secrets doc; schedule workflow secret names documented.
3. `apply-github-branch-protection.mjs` dry-run + `branch-protection-sync.yml`; HTTP status routes.

## Sonraki

Hardware present queue submit; Grafana live apply gate in org; branch protection live `gh api` with PAT scope audit.
