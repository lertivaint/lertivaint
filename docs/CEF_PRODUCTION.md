# CEF + OSR üretim yolu (Faz 6)

Kabuk (`explorer-desktop`) subprocess renderer’a üretim ortamını `RendererHost` üzerinden iletir.

## Aktifleştirme

```bash
export LERTIVAINT_PRODUCTION_RENDERER=1
export LERTIVAINT_CEF_ROOT=third_party/cef
export LERTIVAINT_CEF_SHIM_PATH=target/cef-shim/build/liblertiva_cef_osr.so
export LERTIVAINT_CEF_SUBPROCESS_PATH=target/cef-shim/build/cef_subprocess_helper
export LD_LIBRARY_PATH=third_party/cef/Release:$LD_LIBRARY_PATH

# Masaüstü texture pipeline (opsiyonel)
export LERTIVAINT_OSR_GPU=1
export LERTIVAINT_OSR_DMABUF=1
```

## Paint backend seçimi

| Koşul | `LERTIVAINT_PAINT_BACKEND` (child) |
|-------|-------------------------------------|
| `LERTIVAINT_PRODUCTION_PAINT_BACKEND` set | aynen |
| `LERTIVAINT_CEF_SHIM_PATH` set | `cef-embed` |
| yalnız `LERTIVAINT_CEF_ROOT` | `cef` |
| aksi | `mock` |

Üretim modu ayrıca child’ta `LERTIVAINT_OSR_SHM=1` varsayılan (üstünde override edilebilir).

## Production renderer profile matrix

`LERTIVAINT_PRODUCTION_RENDERER_PROFILE` — child env preset (yalnız `LERTIVAINT_PRODUCTION_RENDERER=1` iken):

| Profile | Amaç |
|---------|------|
| *(boş)* | Varsayılan: paint backend heuristics + OSR shm |
| `osr-e2e` | CEF SCM→wgpu E2E, Tauri surface/swapchain spikes, metrics |
| `store-sigv4` | Object store SigV4, unified refresh, STS credential refresh, metrics |

Child’ta `LERTIVAINT_PRODUCTION_RENDERER_PROFILE_APPLIED` ile doğrulanır.

Integration HTTP (production server): `GET /v1/status/renderer-profile` — aktif profile + catalog eşleşmesi. Prometheus scrape: `/v1/metrics/prometheus` (`LERTIVAINT_OSR_E2E_METRICS=1`). Grafana başlangıç panosu: `docs/grafana/osr-e2e-dashboard.json`. Cloud export spike: `LERTIVAINT_GRAFANA_CLOUD_EXPORT=1` → `GET /v1/status/grafana-cloud` (bkz. `docs/grafana/cloud-export.md`).

Tauri canlı yüzey spike: `LERTIVAINT_TAURI_WGPU_SURFACE_LIVE=1` + `stage_osr_gpu_live_surface_view`.

Pencere swapchain present: `LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT=1` + `stage_osr_gpu_window_present_view`.

Deploy profile: `LERTIVAINT_DEPLOY_RENDERER_PROFILE` — production deploy artifact (`deploy-renderer-profile.env`) ve `GET /v1/status/deploy-profile`. Ortam eşlemesi: `LERTIVAINT_DEPLOY_ENV` + `docs/deploy/profile-by-env.json`; GitHub secret `DEPLOY_RENDERER_PROFILE`.

Donanım present hook: `LERTIVAINT_TAURI_WGPU_HW_PRESENT=1` + `stage_osr_gpu_hw_present_view`.

Vulkan present kuyruk spike: `LERTIVAINT_VULKAN_PRESENT_QUEUE=1` + `stage_osr_gpu_vulkan_present_view`. `vkQueuePresentKHR` spike: `LERTIVAINT_VULKAN_QUEUE_PRESENT_KHR=1` + `stage_osr_gpu_vk_present_khr_view`. Loader çözümleme: `LERTIVAINT_VULKAN_LOADER_PRESENT_KHR=1` + `stage_osr_gpu_vk_loader_present_view`. Linux dlsym: `LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR=1` + `stage_osr_gpu_vk_dlsym_present_view`. Swapchain dispatch spike: `LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR=1` + `stage_osr_gpu_vk_dispatch_present_view`. HW queue submit: `LERTIVAINT_VULKAN_HW_QUEUE_SUBMIT=1` + `stage_osr_gpu_vk_hw_queue_submit_view`. Present sync: `LERTIVAINT_VULKAN_PRESENT_SYNC=1` + `stage_osr_gpu_vk_present_sync_view`. Acquire image: `LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE=1` + `stage_osr_gpu_vk_acquire_next_image_view`. WSI platform surface: `LERTIVAINT_VULKAN_WSI_SURFACE=1` + `stage_osr_gpu_vk_wsi_surface_view`. Swapchain extent: `LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT=1` + `stage_osr_gpu_vk_swapchain_extent_view`. Swapchain image count: `LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT=1` + `stage_osr_gpu_vk_swapchain_image_count_view`. Swapchain recreate: `LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE=1` + `stage_osr_gpu_vk_swapchain_recreate_view`. Present region: `LERTIVAINT_VULKAN_PRESENT_REGION=1` + `stage_osr_gpu_vk_present_region_view`. Present timing: `LERTIVAINT_VULKAN_PRESENT_TIMING=1` + `stage_osr_gpu_vk_present_timing_view`. Present FIFO: `LERTIVAINT_VULKAN_PRESENT_MODE_FIFO=1` + `stage_osr_gpu_vk_present_mode_fifo_view`. Present wait idle: `LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE=1` + `stage_osr_gpu_vk_present_wait_idle_view`. Present fence recycle: `LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE=1` + `stage_osr_gpu_vk_present_fence_recycle_view`. Present semaphore pool: `LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL=1` + `stage_osr_gpu_vk_present_semaphore_pool_view`. Present shared image: `LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE=1` + `stage_osr_gpu_vk_present_shared_image_view`. Present compositor: `LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER=1` + `stage_osr_gpu_vk_present_compositor_layer_view`. Present HDR metadata: `LERTIVAINT_VULKAN_PRESENT_HDR_METADATA=1` + `stage_osr_gpu_vk_present_hdr_metadata_view`. Present color space: `LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE=1` + `stage_osr_gpu_vk_present_color_space_view`. Present gamma ramp: `LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP=1` + `stage_osr_gpu_vk_present_gamma_ramp_view`. Present EOTF: `LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE=1` + `stage_osr_gpu_vk_present_eotf_curve_view`. Present tonemap LUT: `LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT=1` + `stage_osr_gpu_vk_present_tonemap_lut_view`. Present wide-gamut: `LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX=1` + `stage_osr_gpu_vk_present_wide_gamut_matrix_view`. Present chromatic: `LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION=1` + `stage_osr_gpu_vk_present_chromatic_adaptation_view`. Present white-point: `LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM=1` + `stage_osr_gpu_vk_present_white_point_trim_view`. Present contrast: `LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE=1` + `stage_osr_gpu_vk_present_contrast_reserve_view`. Present PQ: `LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER=1` + `stage_osr_gpu_vk_present_perceptual_quantizer_view`. Present HLG: `LERTIVAINT_VULKAN_PRESENT_HLG_OOTF=1` + `stage_osr_gpu_vk_present_hlg_ootf_view`. Present SDR fallback: `LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE=1` + `stage_osr_gpu_vk_present_sdr_fallback_curve_view`. Present display LUT: `LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT=1` + `stage_osr_gpu_vk_present_display_mapping_lut_view`. Present metadata tag: `LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG=1` + `stage_osr_gpu_vk_present_metadata_embed_tag_view`. Present frame stamp: `LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH=1` + `stage_osr_gpu_vk_present_frame_stamp_hash_view`. Present overlay blend: `LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND=1` + `stage_osr_gpu_vk_present_overlay_blend_view`. Present damage region clip: `LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP=1` + `stage_osr_gpu_vk_present_damage_region_clip_view`. Present HDR static metadata: `LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK=1` + `stage_osr_gpu_vk_present_hdr_static_metadata_block_view`. Present wait idle barrier: `LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER=1` + `stage_osr_gpu_vk_present_wait_idle_barrier_view`. Grafana contact API: `LERTIVAINT_GRAFANA_CONTACT_API=1`; apply/sync: `scripts/apply-grafana-contact.mjs`, `verify-grafana-contact-sync.mjs`. Deploy: `docs/deploy/github-environments.md`, koruma: `docs/deploy/github-environment-protection.md`, org reviewer: `docs/deploy/org-reviewer-enforcement.md`. Branch ↔ env: `docs/deploy/branch-protection-environment-link.md`. Grafana zamanlama: `.github/workflows/grafana-contact-schedule.yml`; org secrets: `docs/deploy/grafana-org-secrets.md`. Branch API: `scripts/apply-github-branch-protection.mjs`, workflow `branch-protection-sync.yml`. Grafana live gate: `LERTIVAINT_GRAFANA_ORG_APPLY_GATE=1`. PAT audit: `docs/deploy/github-pat-scope-audit.md`. Grafana audit export: `docs/deploy/grafana-apply-audit-export.md`. Live branch PUT: `branch-protection-sync` + `apply-github-branch-protection.mjs`. Audit ship: `docs/deploy/grafana-audit-object-store.md`. Audit SigV4 PUT: `docs/deploy/grafana-audit-sigv4-put.md`. Branch drift: `docs/deploy/branch-protection-drift.md`. Drift Grafana alert: `docs/deploy/branch-drift-grafana-alert.md`. Audit presign GET: `docs/deploy/grafana-audit-presign-get.md`. Drift Slack: `docs/deploy/branch-drift-slack-webhook.md`. Audit lifecycle tag: `docs/deploy/grafana-audit-lifecycle-tag.md`. Drift PagerDuty: `docs/deploy/branch-drift-pagerduty.md`. Audit object version: `docs/deploy/grafana-audit-object-version.md`. Drift Opsgenie: `docs/deploy/branch-drift-opsgenie.md`. Audit glacier: `docs/deploy/grafana-audit-glacier-transition.md`. Drift Statuspage: `docs/deploy/branch-drift-statuspage.md`. Audit legal hold: `docs/deploy/grafana-audit-legal-hold.md`. Drift incident.io: `docs/deploy/branch-drift-incidentio.md`. Audit MFA delete: `docs/deploy/grafana-audit-mfa-delete-lock.md`. Drift Zenduty: `docs/deploy/branch-drift-zenduty.md`. Audit replication: `docs/deploy/grafana-audit-replication-lock.md`. Drift Splunk HEC: `docs/deploy/branch-drift-splunk-hec.md`. Audit inventory: `docs/deploy/grafana-audit-inventory-manifest.md`. Drift Datadog: `docs/deploy/branch-drift-datadog-events.md`. Audit restore point: `docs/deploy/grafana-audit-restore-point.md`. Drift New Relic: `docs/deploy/branch-drift-newrelic-events.md`. Audit WORM: `docs/deploy/grafana-audit-worm-lock.md`. Drift Azure Monitor: `docs/deploy/branch-drift-azure-monitor.md`. Audit bucket policy: `docs/deploy/grafana-audit-bucket-policy-lock.md`. Drift Dynatrace: `docs/deploy/branch-drift-dynatrace-events.md`. Audit encryption default: `docs/deploy/grafana-audit-encryption-default.md`. Drift Sumo Logic: `docs/deploy/branch-drift-sumo-logic.md`. Audit inventory verify: `docs/deploy/grafana-audit-inventory-verify.md`. Drift VictorOps: `docs/deploy/branch-drift-victorops.md`. Audit access log ship: `docs/deploy/grafana-audit-access-log-ship.md`. Drift xMatters: `docs/deploy/branch-drift-xmatters.md`. Audit multipart upload: `docs/deploy/grafana-audit-multipart-upload.md`. Drift ServiceNow: `docs/deploy/branch-drift-servicenow.md`. Audit checksum manifest: `docs/deploy/grafana-audit-checksum-manifest.md`. Drift Jira: `docs/deploy/branch-drift-jira.md`. Audit event notify: `docs/deploy/grafana-audit-event-notify.md`. Drift Linear: `docs/deploy/branch-drift-linear.md`. Glacier restore notify: `docs/deploy/grafana-audit-glacier-restore-notify.md`. Drift GitLab: `docs/deploy/branch-drift-gitlab.md`. Replicate notify: `docs/deploy/grafana-audit-replicate-notify.md`. Drift Azure DevOps: `docs/deploy/branch-drift-azure-devops.md`. Inventory delivery notify: `docs/deploy/grafana-audit-inventory-delivery-notify.md`. Drift Opsgenie escalation: `docs/deploy/branch-drift-opsgenie-escalation.md`. Legal-hold release notify: `docs/deploy/grafana-audit-legal-hold-release-notify.md`. Drift New Relic issue: `docs/deploy/branch-drift-newrelic-issue.md`. MFA delete complete notify: `docs/deploy/grafana-audit-mfa-delete-complete-notify.md`. Drift PagerDuty schedule: `docs/deploy/branch-drift-pagerduty-schedule.md`. WORM lock complete notify: `docs/deploy/grafana-audit-worm-lock-complete-notify.md`. Drift Statuspage component: `docs/deploy/branch-drift-statuspage-component.md`. Checksum manifest notify: `docs/deploy/grafana-audit-checksum-manifest-notify.md`. Drift VictorOps timeline: `docs/deploy/branch-drift-victorops-timeline.md`. Presign expiry notify: `docs/deploy/grafana-audit-presign-expiry-notify.md`. Drift xMatters note: `docs/deploy/branch-drift-xmatters-note.md`. Ship completion notify: `docs/deploy/grafana-audit-ship-completion-notify.md`. Drift ServiceNow catalog: `docs/deploy/branch-drift-servicenow-catalog.md`. Replication lag notify: `docs/deploy/grafana-audit-replication-lag-notify.md`. Drift Splunk saved search: `docs/deploy/branch-drift-splunk-saved-search.md`. Inventory stale notify: `docs/deploy/grafana-audit-inventory-stale-notify.md`. Drift Datadog monitor mute: `docs/deploy/branch-drift-datadog-monitor-mute.md`. Legal hold pending notify: `docs/deploy/grafana-audit-legal-hold-pending-notify.md`. Drift New Relic deployment marker: `docs/deploy/branch-drift-newrelic-deployment-marker.md`. Restore point expiry notify: `docs/deploy/grafana-audit-restore-point-expiry-notify.md`. Drift Incident.io timeline note: `docs/deploy/branch-drift-incidentio-timeline-note.md`.

## Texture zinciri (desktop)

1. Renderer: `bgra8_cef_onpaint` → tam çözünürlük SHM (`read_osr_shm`)
2. Desktop: `stage_osr_dmabuf` / `stage_osr_gpu_texture` (mevcut Tauri komutları)
3. CEF binary yoksa mock backend — CI değişmez

## Referans

- [CEF_BUILD.md](CEF_BUILD.md)
- [ADR-045](adr/045-cef-production-renderer-env.md)
