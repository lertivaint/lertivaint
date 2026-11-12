# ADR-071: Faz 30 — vkQueuePresentKHR, Grafana contact apply, env protection

## Durum

Kabul — spike.

## Karar

1. `LERTIVAINT_VULKAN_QUEUE_PRESENT_KHR=1` → `vulkan_queue_present_khr_spike` + `stage_osr_gpu_vk_present_khr_view`.
2. `scripts/apply-grafana-contact.mjs` (`--dry-run` default); `LERTIVAINT_GRAFANA_CONTACT_APPLY=1` for live POST.
3. `environment-protection-rules.json` + `verify-github-environment-protection.mjs` in deploy validate.

## Sonraki

Loader-linked vkQueuePresentKHR; Grafana contact sync CI; required reviewers enforced in org settings.
