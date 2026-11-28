//! Production renderer subprocess environment (`LERTIVAINT_PRODUCTION_RENDERER`).

use lertiva_core::sandbox::sandbox_enforcement_enabled;
use std::process::Command;

const PASSTHROUGH: &[&str] = &[
    "LERTIVAINT_DEVTOOLS",
    "LERTIVAINT_DEVTOOLS_PORT",
    "LERTIVAINT_DEVTOOLS_BIND",
    "LERTIVAINT_DEVTOOLS_POLICY_REMOTE",
    "REMOTE_DEBUGGING_PORT",
    "LERTIVAINT_PRODUCTION_RENDERER_PROFILE",
    "LERTIVAINT_OSR_E2E_METRICS",
    "LERTIVAINT_CEF_ROOT",
    "LERTIVAINT_CEF_SHIM_PATH",
    "LERTIVAINT_CEF_SUBPROCESS_PATH",
    "LERTIVAINT_CEF_MAIN_BUNDLE_PATH",
    "LERTIVAINT_MACOS_CEF_STAGE_DIR",
    "LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE",
    "DYLD_LIBRARY_PATH",
    "DYLD_FRAMEWORK_PATH",
    "LD_LIBRARY_PATH",
    "LERTIVAINT_OSR_PREVIEW_WIDTH",
    "LERTIVAINT_OSR_PREVIEW_HEIGHT",
    "LERTIVAINT_OSR_VIEW_WIDTH",
    "LERTIVAINT_OSR_VIEW_HEIGHT",
    "LERTIVAINT_OSR_DEVICE_SCALE",
    "LERTIVAINT_OSR_SHM",
    "LERTIVAINT_OSR_SHM_DIR",
    "LERTIVAINT_OSR_FD",
    "LERTIVAINT_OSR_DMABUF",
    "LERTIVAINT_OSR_DMABUF_ZERO_COPY",
    "LERTIVAINT_OSR_DMABUF_FD",
    "LERTIVAINT_CEF_ACCELERATED_FD",
    "LERTIVAINT_CEF_ACCELERATED_SHIM",
    "LERTIVAINT_CEF_DUMB_BUFFER_HANDOFF",
    "LERTIVAINT_CEF_ACCELERATED_DUMB_FD",
    "LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE",
    "LERTIVAINT_VULKAN_IMPORT_MEMORY_FD_KHR",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_REFRESH_MAX",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MS",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_EXPONENTIAL",
    "LERTIVAINT_CEF_REAL_DMABUF_FD",
    "LERTIVAINT_VULKAN_MEMORY_BIND",
    "LERTIVAINT_VULKAN_BIND_IMAGE_MEMORY2",
    "LERTIVAINT_VULKAN_REAL_MEMORY_BIND",
    "LERTIVAINT_CEF_FD_PRIME_SCM",
    "LERTIVAINT_CEF_SCM_DMABUF_VALIDATE",
    "LERTIVAINT_CEF_SCM_WGPU_E2E",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_JITTER",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_MS",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_JITTER_RANDOM",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_BACKOFF_MAX_MS",
    "LERTIVAINT_VULKAN_DUMB_PRIME_IMPORT",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH",
    "LERTIVAINT_OBJECT_STORE_UNIFIED_REFRESH",
    "LERTIVAINT_OSR_FD_PRIME_SCM",
    "LERTIVAINT_OSR_FD_RAW_BGRA",
    "LERTIVAINT_OBJECT_STORE_SIGV4",
    "LERTIVAINT_S3_ACCESS_KEY_ID",
    "LERTIVAINT_S3_SECRET_ACCESS_KEY",
    "LERTIVAINT_S3_REGION",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_EXPIRES",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_IAM",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_ALLOW_PREFIX",
    "LERTIVAINT_S3_SESSION_TOKEN",
    "LERTIVAINT_OSR_DMABUF_REAL_FD",
    "LERTIVAINT_VULKAN_DMABUF_IMPORT",
    "LERTIVAINT_DMA_BUF_IOCTL",
    "LERTIVAINT_WGPU_TEXTURE_BIND",
    "LERTIVAINT_OBJECT_STORE_STS",
    "LERTIVAINT_STS_SESSION_JSON",
    "LERTIVAINT_OBJECT_STORE_IAM_POLICY_STRICT",
    "LERTIVAINT_DMA_BUF_EXPORTER",
    "LERTIVAINT_WGPU_EXTERNAL_TEXTURE_BIND",
    "LERTIVAINT_STS_ASSUME_ROLE",
    "LERTIVAINT_STS_ASSUME_ROLE_ARN",
    "LERTIVAINT_STS_ASSUME_ROLE_MOCK_JSON",
    "LERTIVAINT_STS_ASSUME_ROLE_LIVE",
    "LERTIVAINT_KMS_DMABUF_EXPORT",
    "LERTIVAINT_KMS_DUMB_BUFFER_IOCTL",
    "LERTIVAINT_KMS_DUMB_BUFFER_PRIME",
    "LERTIVAINT_DRM_DEVICE",
    "LERTIVAINT_WGPU_EXTERNAL_TEXTURE_API",
    "LERTIVAINT_WGPU_EXTERNAL_TEXTURE_CREATE",
    "LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE",
    "LERTIVAINT_WGPU_VALIDATED_PRIME_IMPORT",
    "LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE",
    "LERTIVAINT_TAURI_WGPU_SWAPCHAIN_PRESENT",
    "LERTIVAINT_TAURI_WGPU_SURFACE_SWAPCHAIN",
    "LERTIVAINT_TAURI_WGPU_SURFACE_LIVE",
    "LERTIVAINT_GRAFANA_CLOUD_EXPORT",
    "LERTIVAINT_GRAFANA_CLOUD_STACK",
    "LERTIVAINT_GRAFANA_CLOUD_PROM_URL",
    "LERTIVAINT_DEPLOY_RENDERER_PROFILE",
    "LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT",
    "LERTIVAINT_TAURI_WGPU_HW_PRESENT",
    "LERTIVAINT_GRAFANA_ALERT_CHANNELS",
    "LERTIVAINT_GRAFANA_ALERT_CHANNEL",
    "LERTIVAINT_DEPLOY_ENV",
    "LERTIVAINT_DEPLOY_RENDERER_PROFILE_SECRET",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE",
    "LERTIVAINT_GRAFANA_CONTACT_API",
    "LERTIVAINT_GRAFANA_CONTACT_API_URL",
    "LERTIVAINT_GRAFANA_CONTACT_APPLY",
    "LERTIVAINT_GRAFANA_CONTACT_API_TOKEN",
    "LERTIVAINT_VULKAN_QUEUE_PRESENT_KHR",
    "LERTIVAINT_VULKAN_LOADER_PRESENT_KHR",
    "LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR",
    "LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR",
    "LERTIVAINT_VULKAN_HW_QUEUE_SUBMIT",
    "LERTIVAINT_VULKAN_PRESENT_SYNC",
    "LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE",
    "LERTIVAINT_VULKAN_WSI_SURFACE",
    "LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT",
    "LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT",
    "LERTIVAINT_VULKAN_SWAPCHAIN_MIN_IMAGES",
    "LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE",
    "LERTIVAINT_VULKAN_PRESENT_REGION",
    "LERTIVAINT_VULKAN_PRESENT_TIMING",
    "LERTIVAINT_VULKAN_PRESENT_MODE_FIFO",
    "LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE",
    "LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE",
    "LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL",
    "LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE",
    "LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER",
    "LERTIVAINT_VULKAN_PRESENT_HDR_METADATA",
    "LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE",
    "LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP",
    "LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE",
    "LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT",
    "LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX",
    "LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION",
    "LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM",
    "LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE",
    "LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER",
    "LERTIVAINT_VULKAN_PRESENT_HLG_OOTF",
    "LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE",
    "LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT",
    "LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG",
    "LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH",
    "LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND",
    "LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP",
    "LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK",
    "LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER",
    "LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH",
    "LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP",
    "LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF",
    "LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT",
    "LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL",
    "LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK",
    "LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM",
    "LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_GATE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_GATE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_IDLE_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_WARMUP_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_BARRIER_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_SIGNAL_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH",
    "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH",
    "LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD_STALE_NOTIFY",
    "LERTIVAINT_BRANCH_DRIFT_DYNATRACE_DEPLOYMENT_MARKER_TAG_SYNC",
    "LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET_STALE_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_GLACIER_ARCHIVE_STALE_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_STALE_NOTIFY",
    "LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENT_TAG_SYNC",
    "LERTIVAINT_GRAFANA_AUDIT_GLACIER_RESTORE_STALE_NOTIFY",
    "LERTIVAINT_BRANCH_DRIFT_SPLUNK_INDEX_TAG_SYNC",
    "LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM_LABEL_TAG_SYNC",
    "LERTIVAINT_GRAFANA_APPLY_AUDIT_EXPORT",
    "LERTIVAINT_GRAFANA_AUDIT_OBJECT_STORE",
    "LERTIVAINT_GRAFANA_AUDIT_SIGV4_PUT",
    "LERTIVAINT_BRANCH_PROTECT_DRIFT_DETECT",
    "LERTIVAINT_BRANCH_DRIFT_GRAFANA_ALERT",
    "LERTIVAINT_GRAFANA_AUDIT_PRESIGN_GET",
    "LERTIVAINT_BRANCH_DRIFT_SLACK_WEBHOOK",
    "LERTIVAINT_SLACK_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_LIFECYCLE_TAG",
    "LERTIVAINT_GRAFANA_AUDIT_RETENTION_DAYS",
    "LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_ROUTE",
    "PAGERDUTY_ROUTING_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_OBJECT_VERSION",
    "LERTIVAINT_GRAFANA_AUDIT_VERSION_ID",
    "LERTIVAINT_BRANCH_DRIFT_OPSGENIE_BRIDGE",
    "OPSGENIE_API_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_GLACIER_TRANSITION",
    "LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_UPDATE",
    "STATUSPAGE_API_KEY",
    "STATUSPAGE_PAGE_ID",
    "LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD",
    "LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_WEBHOOK",
    "LERTIVAINT_BRANCH_DRIFT_INCIDENTIO_TIMELINE_NOTE",
    "INCIDENT_IO_API_KEY",
    "INCIDENT_IO_API_URL",
    "INCIDENT_IO_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_LOCK",
    "LERTIVAINT_BRANCH_DRIFT_ZENDUTY_WEBHOOK",
    "LERTIVAINT_BRANCH_DRIFT_ZENDUTY_ONCALL_OVERRIDE",
    "ZENDUTY_INTEGRATION_KEY",
    "ZENDUTY_API_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LOCK",
    "LERTIVAINT_BRANCH_DRIFT_SPLUNK_HEC",
    "LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH",
    "LERTIVAINT_BRANCH_DRIFT_SPLUNK_SAVED_SEARCH_TAG_SYNC",
    "SPLUNK_HEC_URL",
    "SPLUNK_HEC_TOKEN",
    "SPLUNK_REST_URL",
    "SPLUNK_API_TOKEN",
    "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_MANIFEST",
    "LERTIVAINT_BRANCH_DRIFT_DATADOG_EVENTS",
    "LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_MUTE",
    "LERTIVAINT_BRANCH_DRIFT_DATADOG_MONITOR_TAG_SYNC",
    "DATADOG_API_KEY",
    "DATADOG_APP_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT",
    "LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_NOTIFY",
    "GRAFANA_AUDIT_RESTORE_POINT_EXPIRY_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENTS",
    "NEW_RELIC_INSERT_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK",
    "LERTIVAINT_BRANCH_DRIFT_AZURE_MONITOR",
    "AZURE_MONITOR_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_BUCKET_POLICY_LOCK",
    "LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENTS",
    "LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENT_TAG_SYNC",
    "DYNATRACE_API_TOKEN",
    "DYNATRACE_ENV_URL",
    "LERTIVAINT_GRAFANA_AUDIT_ENCRYPTION_DEFAULT",
    "LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC",
    "LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC_EVENT_TAG_SYNC",
    "SUMO_LOGIC_HTTP_COLLECTOR_URL",
    "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_VERIFY",
    "LERTIVAINT_BRANCH_DRIFT_VICTOROPS_ROUTE",
    "VICTOROPS_ROUTING_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP",
    "LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_NOTIFY",
    "GRAFANA_AUDIT_ACCESS_LOG_GAP_STALE_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP_STALE_NOTIFY",
    "GRAFANA_AUDIT_ACCESS_LOG_SHIP_STALE_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_XMATTERS_ROUTE",
    "XMATTERS_API_KEY",
    "XMATTERS_BASE_URL",
    "LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD",
    "LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD_STALE_NOTIFY",
    "GRAFANA_AUDIT_MULTIPART_UPLOAD_STALE_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_SERVICENOW_WEBHOOK",
    "LERTIVAINT_BRANCH_DRIFT_SERVICENOW_CATALOG_TASK",
    "LERTIVAINT_BRANCH_DRIFT_SERVICENOW_CATALOG_TAG_SYNC",
    "SERVICENOW_INSTANCE_URL",
    "SERVICENOW_WEBHOOK_SECRET",
    "LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST",
    "LERTIVAINT_BRANCH_DRIFT_JIRA_ISSUE",
    "LERTIVAINT_BRANCH_DRIFT_JIRA_COMPONENT_SYNC",
    "JIRA_BASE_URL",
    "JIRA_API_TOKEN",
    "LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY_STALE_NOTIFY",
    "GRAFANA_AUDIT_EVENT_NOTIFY_STALE_WEBHOOK_URL",
    "GRAFANA_AUDIT_SNS_TOPIC_ARN",
    "LERTIVAINT_BRANCH_DRIFT_LINEAR_WEBHOOK",
    "LERTIVAINT_BRANCH_DRIFT_LINEAR_LABEL_SYNC",
    "LINEAR_WEBHOOK_URL",
    "LINEAR_API_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_GLACIER_RESTORE_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_GLACIER_ARCHIVE_NOTIFY",
    "GRAFANA_AUDIT_GLACIER_ARCHIVE_WEBHOOK_URL",
    "GRAFANA_AUDIT_RESTORE_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_GITLAB_ISSUE",
    "LERTIVAINT_BRANCH_DRIFT_GITLAB_MR_LABEL_SYNC",
    "GITLAB_API_TOKEN",
    "GITLAB_PROJECT_ID",
    "LERTIVAINT_GRAFANA_AUDIT_REPLICATE_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_REPLICATE_NOTIFY_STALE_NOTIFY",
    "GRAFANA_AUDIT_REPLICATE_NOTIFY_STALE_WEBHOOK_URL",
    "GRAFANA_AUDIT_REPLICATE_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM",
    "LERTIVAINT_BRANCH_DRIFT_AZURE_DEVOPS_WORK_ITEM_LABEL_SYNC",
    "AZURE_DEVOPS_PAT",
    "AZURE_DEVOPS_ORG",
    "AZURE_DEVOPS_PROJECT",
    "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_NOTIFY",
    "GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_STALE_NOTIFY",
    "GRAFANA_AUDIT_INVENTORY_STALE_WEBHOOK_URL",
    "GRAFANA_AUDIT_INVENTORY_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION",
    "LERTIVAINT_BRANCH_DRIFT_OPSGENIE_ESCALATION_TAG_SYNC",
    "LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_RELEASE_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_NOTIFY",
    "GRAFANA_AUDIT_LEGAL_HOLD_PENDING_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_NOTIFY",
    "GRAFANA_AUDIT_LEGAL_HOLD_PENDING_STALE_WEBHOOK_URL",
    "GRAFANA_AUDIT_LEGAL_HOLD_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_NEWRELIC_ISSUE",
    "LERTIVAINT_BRANCH_DRIFT_NEWRELIC_DEPLOYMENT_MARKER",
    "NEW_RELIC_ACCOUNT_ID",
    "LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_COMPLETE_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_PENDING_NOTIFY",
    "GRAFANA_AUDIT_MFA_DELETE_WEBHOOK_URL",
    "GRAFANA_AUDIT_MFA_DELETE_PENDING_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_OVERRIDE",
    "LERTIVAINT_BRANCH_DRIFT_PAGERDUTY_SCHEDULE_TAG_SYNC",
    "PAGERDUTY_API_TOKEN",
    "LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_COMPLETE_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK_PENDING_NOTIFY",
    "GRAFANA_AUDIT_WORM_LOCK_PENDING_WEBHOOK_URL",
    "GRAFANA_AUDIT_WORM_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_STATUSPAGE_COMPONENT",
    "LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST_STALE_NOTIFY",
    "GRAFANA_AUDIT_CHECKSUM_MANIFEST_STALE_WEBHOOK_URL",
    "GRAFANA_AUDIT_CHECKSUM_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_VICTOROPS_TIMELINE",
    "LERTIVAINT_BRANCH_DRIFT_VICTOROPS_TIMELINE_TAG_SYNC",
    "VICTOROPS_API_ID",
    "VICTOROPS_API_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_PRESIGN_EXPIRY_STALE_NOTIFY",
    "GRAFANA_AUDIT_PRESIGN_EXPIRY_STALE_WEBHOOK_URL",
    "GRAFANA_AUDIT_PRESIGN_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_SHIP_COMPLETION_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_SHIP_COMPLETION_STALE_NOTIFY",
    "GRAFANA_AUDIT_SHIP_COMPLETION_WEBHOOK_URL",
    "GRAFANA_AUDIT_SHIP_COMPLETION_STALE_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_NOTIFY",
    "LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LAG_STALE_NOTIFY",
    "GRAFANA_AUDIT_REPLICATION_LAG_WEBHOOK_URL",
    "GRAFANA_AUDIT_REPLICATION_LAG_STALE_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_XMATTERS_BRIDGE_NOTE",
    "LERTIVAINT_BRANCH_DRIFT_XMATTERS_NOTE_TAG_SYNC",
    "LERTIVAINT_GRAFANA_ORG_APPLY_GATE",
    "LERTIVAINT_STS_CREDENTIAL_REFRESH",
    "LERTIVAINT_STS_REFRESH_COALESCE",
    "LERTIVAINT_STS_SESSION_TTL_SECS",
    "LERTIVAINT_STS_SIGV4_ASSUME_ROLE",
    "LERTIVAINT_STS_ENDPOINT",
    "LERTIVAINT_OBJECT_STORE_URL",
    "LERTIVAINT_OBJECT_STORE_S3_COMPAT",
    "LERTIVAINT_OBJECT_STORE_PRESIGN",
    "LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE",
    "LERTIVAINT_S3_ENDPOINT",
    "LERTIVAINT_SECCOMP_PROFILE",
    "LERTIVAINT_SECCOMP_ATTACH",
    "LERTIVAINT_WINDOWS_JOB_OBJECT",
    "LERTIVAINT_WINDOWS_JOB_ATTACH",
];

pub fn production_renderer_profile_catalog() -> &'static [(&'static str, &'static str)] {
    &[
        ("", "default — OSR shm + paint backend heuristics"),
        ("osr-e2e", "CEF OSR E2E dma-buf + GPU memfd + metrics"),
        (
            "store-sigv4",
            "object store SigV4 + unified refresh + E2E metrics",
        ),
    ]
}

pub fn production_renderer_enabled() -> bool {
    std::env::var("LERTIVAINT_PRODUCTION_RENDERER")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn resolve_production_paint_backend() -> String {
    if let Ok(v) = std::env::var("LERTIVAINT_PRODUCTION_PAINT_BACKEND") {
        return v;
    }
    if std::env::var("LERTIVAINT_CEF_SHIM_PATH").is_ok() {
        return "cef-embed".into();
    }
    if std::env::var("LERTIVAINT_CEF_ROOT").is_ok() {
        return "cef".into();
    }
    // UD1.1 — üretim child varsayılanı CEF embed (shim yoksa cef-embed-error).
    "cef-embed".into()
}

/// Resolved profile id for production renderer child (explicit env → deploy map → empty).
pub fn effective_production_renderer_profile() -> String {
    if let Ok(v) = std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE") {
        if !v.is_empty() {
            return v;
        }
    }
    if let Ok(v) = std::env::var("LERTIVAINT_DEPLOY_RENDERER_PROFILE") {
        if !v.is_empty() {
            return v;
        }
    }
    match std::env::var("LERTIVAINT_DEPLOY_ENV").as_deref() {
        Ok("staging") | Ok("production") => "osr-e2e".into(),
        _ => String::new(),
    }
}

const DESKTOP_OSR_E2E_PRESETS: &[(&str, &str)] = &[
    ("LERTIVAINT_OSR_DMABUF", "1"),
    ("LERTIVAINT_OSR_FD", "1"),
    ("LERTIVAINT_OSR_GPU", "1"),
    ("LERTIVAINT_OSR_GPU_MEMFD", "1"),
    ("LERTIVAINT_CEF_SCM_WGPU_E2E", "1"),
    ("LERTIVAINT_CEF_FD_PRIME_SCM", "1"),
    ("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE", "1"),
    ("LERTIVAINT_TAURI_WGPU_SWAPCHAIN_PRESENT", "1"),
    ("LERTIVAINT_OSR_E2E_METRICS", "1"),
];

/// Desktop shell: enable production renderer subprocess + Tauri texture chain (ADR-063/065).
pub fn bootstrap_desktop_engine_environment() {
    super::macos_cef_bundle::apply_macos_cef_bundle_env_if_unset();
    lertiva_core::sandbox::apply_macos_embedded_unsigned_daily_driver_env();
    lertiva_core::sandbox::align_macos_embedded_child_sandbox_env();
    if super::macos_cef_bundle::load_macos_cef_bundle_manifest().is_some_and(|m| m.staged) {
        lertiva_core::osr_macos::apply_macos_metal_product_env_if_unset();
        lertiva_core::osr_shm::apply_product_osr_shm_env_if_unset();
        if std::env::var("LERTIVAINT_MACOS_DESKTOP_BETA").is_err() {
            std::env::set_var("LERTIVAINT_MACOS_DESKTOP_BETA", "1");
        }
        if std::env::var("LERTIVAINT_SHELL_IFRAME_FALLBACK").is_err() {
            std::env::set_var("LERTIVAINT_SHELL_IFRAME_FALLBACK", "0");
        }
    }
    if std::env::var("LERTIVAINT_PRODUCTION_RENDERER").is_err() {
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER", "1");
    }
    if std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE").is_err() {
        let inferred = effective_production_renderer_profile();
        if !inferred.is_empty() {
            std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", &inferred);
        }
    }
    if !production_renderer_enabled() {
        return;
    }
    let profile = effective_production_renderer_profile();
    if profile == "osr-e2e" && !super::macos_cef_bundle::macos_cef_bundle_runtime_ready() {
        for (key, value) in DESKTOP_OSR_E2E_PRESETS {
            if std::env::var(key).is_err() {
                std::env::set_var(key, *value);
            }
        }
    }
}

fn apply_production_renderer_profile(cmd: &mut Command) {
    let profile = effective_production_renderer_profile();
    if !profile.is_empty() {
        cmd.env("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", &profile);
    }
    let presets: &[(&str, &str)] = match profile.as_str() {
        "osr-e2e" | "e2e" => &[
            ("LERTIVAINT_OSR_DMABUF", "1"),
            ("LERTIVAINT_OSR_FD", "1"),
            ("LERTIVAINT_OSR_GPU", "1"),
            ("LERTIVAINT_OSR_GPU_MEMFD", "1"),
            ("LERTIVAINT_OSR_DMABUF_ZERO_COPY", "1"),
            ("LERTIVAINT_CEF_SCM_WGPU_E2E", "1"),
            ("LERTIVAINT_CEF_FD_PRIME_SCM", "1"),
            ("LERTIVAINT_CEF_SCM_DMABUF_VALIDATE", "1"),
            ("LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE", "1"),
            ("LERTIVAINT_WGPU_VALIDATED_PRIME_IMPORT", "1"),
            ("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE", "1"),
            ("LERTIVAINT_WGPU_CREATE_EXTERNAL_TEXTURE", "1"),
            ("LERTIVAINT_TAURI_WGPU_SWAPCHAIN_PRESENT", "1"),
            ("LERTIVAINT_TAURI_WGPU_SURFACE_SWAPCHAIN", "1"),
            ("LERTIVAINT_TAURI_WGPU_SURFACE_LIVE", "1"),
            ("LERTIVAINT_TAURI_WGPU_WINDOW_PRESENT", "1"),
            ("LERTIVAINT_TAURI_WGPU_HW_PRESENT", "1"),
            ("LERTIVAINT_GRAFANA_ALERT_CHANNELS", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE", "1"),
            ("LERTIVAINT_GRAFANA_CONTACT_API", "1"),
            ("LERTIVAINT_VULKAN_QUEUE_PRESENT_KHR", "1"),
            ("LERTIVAINT_VULKAN_LOADER_PRESENT_KHR", "1"),
            ("LERTIVAINT_VULKAN_DLSYM_PRESENT_KHR", "1"),
            ("LERTIVAINT_VULKAN_DISPATCH_PRESENT_KHR", "1"),
            ("LERTIVAINT_VULKAN_HW_QUEUE_SUBMIT", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_SYNC", "1"),
            ("LERTIVAINT_VULKAN_ACQUIRE_NEXT_IMAGE", "1"),
            ("LERTIVAINT_VULKAN_WSI_SURFACE", "1"),
            ("LERTIVAINT_VULKAN_SWAPCHAIN_EXTENT", "1"),
            ("LERTIVAINT_VULKAN_SWAPCHAIN_IMAGE_COUNT", "1"),
            ("LERTIVAINT_VULKAN_SWAPCHAIN_RECREATE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_REGION", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_TIMING", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_MODE_FIFO", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_HDR_METADATA", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_COLOR_SPACE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_GAMMA_RAMP", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_EOTF_CURVE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_TONEMAP_LUT", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_WIDE_GAMUT_MATRIX", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_CHROMATIC_ADAPTATION", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_WHITE_POINT_TRIM", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_CONTRAST_RESERVE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_PERCEPTUAL_QUANTIZER", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_HLG_OOTF", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_SDR_FALLBACK_CURVE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_DISPLAY_MAPPING_LUT", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_METADATA_EMBED_TAG", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_FRAME_STAMP_HASH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_OVERLAY_BLEND", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_DAMAGE_REGION_CLIP", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_HDR_STATIC_METADATA_BLOCK", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_WAIT_IDLE_BARRIER", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_FENCE_RECYCLE_BATCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_SEMAPHORE_POOL_WARMUP", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_SHARED_IMAGE_HANDOFF", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_COMPOSITOR_LAYER_SUBMIT", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_FRAME_LATCH_SIGNAL", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_DISPLAY_REFRESH_TICK", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_VSYNC_ARM", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_SWAPCHAIN_RETIRE_HANDSHAKE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_FENCE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_BARRIER", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_IDLE_SIGNAL", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_FENCE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_SIGNAL", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_BARRIER", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_HANDSHAKE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_SIGNAL", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_FENCE", "1"),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_HANDSHAKE",
                "1",
            ),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_GATE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_GATE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_GATE", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_RETIRE_DEFER_GATE", "1"),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_RECYCLE_DEFER",
                "1",
            ),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_IDLE_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_FLUSH_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_DRAIN_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARMUP_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_BARRIER_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPLETION_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_SIGNAL_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_TEARDOWN_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_RESET_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_REINIT_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_DEVICE_RELINK_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_WARM_RESUME_STRETCH", "1"),
            ("LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_RELINK_STRETCH", "1"),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_STRETCH",
                "1",
            ),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_COMPOSITOR_YIELD_STRETCH",
                "1",
            ),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_REFRESH_CADENCE_STRETCH",
                "1",
            ),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_SUBMIT_THROTTLE_STRETCH",
                "1",
            ),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_DISPLAY_PHASE_LOCK_STRETCH",
                "1",
            ),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_FRAME_PACING_LATCH_STRETCH",
                "1",
            ),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_SWAPCHAIN_TICK_ALIGN_STRETCH",
                "1",
            ),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_VSYNC_REARM_LATCH_STRETCH",
                "1",
            ),
            (
                "LERTIVAINT_VULKAN_PRESENT_QUEUE_PRESENT_RESUBMIT_GATE_STRETCH",
                "1",
            ),
            ("LERTIVAINT_OSR_E2E_METRICS", "1"),
        ],
        "store-sigv4" => &[
            ("LERTIVAINT_OBJECT_STORE_SIGV4", "1"),
            ("LERTIVAINT_OBJECT_STORE_S3_COMPAT", "1"),
            ("LERTIVAINT_OBJECT_STORE_UNIFIED_REFRESH", "1"),
            ("LERTIVAINT_OBJECT_STORE_PRESIGN_403_REFRESH", "1"),
            ("LERTIVAINT_STS_CREDENTIAL_REFRESH", "1"),
            ("LERTIVAINT_OSR_E2E_METRICS", "1"),
        ],
        _ => return,
    };
    for (key, value) in presets {
        if std::env::var(key).is_err() {
            cmd.env(key, *value);
        }
    }
    cmd.env("LERTIVAINT_PRODUCTION_RENDERER_PROFILE_APPLIED", &profile);
}

#[cfg(target_os = "macos")]
fn macos_embedded_cef_bundle_child() -> bool {
    super::macos_cef_bundle::load_macos_cef_bundle_manifest()
        .map(|m| m.staged && m.cef_framework_embedded)
        .unwrap_or(false)
        || std::env::var("LERTIVAINT_CEF_EMBEDDED_IN_APP")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false)
}

#[cfg(target_os = "macos")]
fn apply_macos_bundled_renderer_dyld(cmd: &mut Command) {
    if !macos_embedded_cef_bundle_child() {
        return;
    }
    let Some(root) = super::macos_cef_bundle::resolve_macos_cef_bundle_root() else {
        return;
    };
    let lib = root.join("lib");
    if !lib.is_dir() {
        return;
    }
    let prefix = lib.to_string_lossy().into_owned();
    let dyld = std::env::var("DYLD_LIBRARY_PATH")
        .map(|existing| format!("{prefix}:{existing}"))
        .unwrap_or(prefix);
    cmd.env("DYLD_LIBRARY_PATH", dyld);
}

#[cfg(target_os = "macos")]
fn embedded_macos_production_sandbox_child_default() -> bool {
    lertiva_core::sandbox::production_sandbox_preference_enabled()
}

fn apply_macos_seatbelt_renderer_default(cmd: &mut Command) {
    #[cfg(target_os = "macos")]
    {
        if let Ok(v) = std::env::var("LERTIVAINT_MACOS_SEATBELT_RENDERER") {
            cmd.env("LERTIVAINT_MACOS_SEATBELT_RENDERER", v);
            return;
        }
        let beta = std::env::var("LERTIVAINT_MACOS_DESKTOP_BETA")
            .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
            .unwrap_or(false);
        let embedded = macos_embedded_cef_bundle_child();
        let enable = !beta && (!embedded || embedded_macos_production_sandbox_child_default());
        cmd.env(
            "LERTIVAINT_MACOS_SEATBELT_RENDERER",
            if enable { "1" } else { "0" },
        );
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = cmd;
    }
}

#[cfg(target_os = "macos")]
fn clamp_embedded_macos_child_sandbox_enforce(cmd: &mut Command) {
    if !macos_embedded_cef_bundle_child() {
        return;
    }
    cmd.env(
        "LERTIVAINT_SANDBOX_ENFORCE",
        if lertiva_core::sandbox::macos_cef_child_sandbox_enforce() {
            "1"
        } else {
            "0"
        },
    );
}

#[cfg(not(target_os = "macos"))]
#[allow(dead_code)]
fn clamp_embedded_macos_child_sandbox_enforce(cmd: &mut Command) {
    let _ = cmd;
}

fn apply_cef_sandbox_child_defaults(cmd: &mut Command) {
    #[cfg(target_os = "macos")]
    if macos_embedded_cef_bundle_child() {
        clamp_embedded_macos_child_sandbox_enforce(cmd);
        apply_macos_seatbelt_renderer_default(cmd);
        if std::env::var("LERTIVAINT_CEF_SUBPROCESS_PATH").is_err() {
            if let (Some(root), Some(manifest)) = (
                super::macos_cef_bundle::resolve_macos_cef_bundle_root(),
                super::macos_cef_bundle::load_macos_cef_bundle_manifest(),
            ) {
                if let Some(helper) =
                    super::macos_cef_bundle::resolve_macos_cef_subprocess_helper(&root, &manifest)
                {
                    cmd.env("LERTIVAINT_CEF_SUBPROCESS_PATH", helper);
                }
            }
        }
        return;
    }
    if std::env::var("LERTIVAINT_SANDBOX_ENFORCE").is_err() {
        cmd.env("LERTIVAINT_SANDBOX_ENFORCE", "1");
    }
    #[cfg(target_os = "linux")]
    if std::env::var("LERTIVAINT_SECCOMP_PROFILE").is_err()
        && lertiva_core::sandbox::sandbox_enforcement_enabled()
    {
        cmd.env("LERTIVAINT_SECCOMP_PROFILE", "bpf-renderer-minimal");
    }
    #[cfg(target_os = "windows")]
    if std::env::var(lertiva_core::windows_sandbox::WINDOWS_JOB_OBJECT_ENV).is_err()
        && lertiva_core::sandbox::sandbox_enforcement_enabled()
    {
        cmd.env(lertiva_core::windows_sandbox::WINDOWS_JOB_OBJECT_ENV, "1");
    }
    apply_macos_seatbelt_renderer_default(cmd);
    if std::env::var("LERTIVAINT_CEF_SUBPROCESS_PATH").is_err() {
        let helper = std::path::Path::new("target/cef-shim/build/cef_subprocess_helper");
        if helper.is_file() {
            cmd.env("LERTIVAINT_CEF_SUBPROCESS_PATH", helper);
        }
    }
}

#[cfg(target_os = "macos")]
fn clamp_embedded_macos_child_osr_e2e_leaks(cmd: &mut Command) {
    cmd.env("LERTIVAINT_CEF_ENABLE_GPU", "0");
    for (key, value) in [
        ("LERTIVAINT_MACOS_METAL_EXTERNAL_TEXTURE", "0"),
        ("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE", "0"),
        ("LERTIVAINT_OSR_GPU", "0"),
        ("LERTIVAINT_OSR_DMABUF", "0"),
        ("LERTIVAINT_OSR_FD", "0"),
        ("LERTIVAINT_CEF_SCM_WGPU_E2E", "0"),
        ("LERTIVAINT_CEF_FD_PRIME_SCM", "0"),
        ("LERTIVAINT_CEF_ACCELERATED_PAINT_LIVE", "0"),
    ] {
        cmd.env(key, value);
    }
}

#[cfg(target_os = "macos")]
fn apply_macos_embedded_cef_renderer_env(cmd: &mut Command) {
    if !macos_embedded_cef_bundle_child() {
        return;
    }
    clamp_embedded_macos_child_osr_e2e_leaks(cmd);
    let Some(root) = super::macos_cef_bundle::resolve_macos_cef_bundle_root() else {
        clamp_embedded_macos_child_sandbox_enforce(cmd);
        return;
    };
    let Some(manifest) = super::macos_cef_bundle::load_macos_cef_bundle_manifest() else {
        clamp_embedded_macos_child_sandbox_enforce(cmd);
        return;
    };
    cmd.env("LERTIVAINT_MACOS_CEF_STAGE_DIR", &root);
    if std::env::var("LERTIVAINT_CEF_EMBEDDED_IN_APP").is_err() {
        cmd.env("LERTIVAINT_CEF_EMBEDDED_IN_APP", "1");
    }
    if std::env::var("LERTIVAINT_CEF_ROOT").is_err() && root.join("Resources").is_dir() {
        cmd.env("LERTIVAINT_CEF_ROOT", &root);
    }
    if let Some(exec) = super::macos_cef_bundle::resolve_macos_cef_renderer_executable() {
        cmd.env("LERTIVAINT_RENDERER_BIN", exec);
    }
    if let Some(app) = super::macos_cef_bundle::macos_cef_renderer_app_bundle_path(&root, &manifest)
    {
        if std::env::var("LERTIVAINT_CEF_MAIN_BUNDLE_PATH").is_err() {
            cmd.env("LERTIVAINT_CEF_MAIN_BUNDLE_PATH", &app);
        }
    }
    if let Some(rel) = &manifest.shim_dylib_relative {
        let shim = root.join(rel.trim_start_matches('/'));
        if shim.is_file() && std::env::var("LERTIVAINT_CEF_SHIM_PATH").is_err() {
            cmd.env("LERTIVAINT_CEF_SHIM_PATH", shim);
        }
    }
    if std::env::var("LERTIVAINT_MACOS_DESKTOP_BETA").is_err() {
        cmd.env("LERTIVAINT_MACOS_DESKTOP_BETA", "1");
    }
    if std::env::var("LERTIVAINT_CEF_OSR_TIMEOUT_MS").is_err() {
        cmd.env("LERTIVAINT_CEF_OSR_TIMEOUT_MS", "90000");
    }
    if std::env::var("LERTIVAINT_OSR_VIEW_WIDTH").is_err() {
        cmd.env("LERTIVAINT_OSR_VIEW_WIDTH", "1536");
    }
    if std::env::var("LERTIVAINT_OSR_VIEW_HEIGHT").is_err() {
        cmd.env("LERTIVAINT_OSR_VIEW_HEIGHT", "864");
    }
    if std::env::var("LERTIVAINT_OSR_DEVICE_SCALE").is_err() {
        cmd.env("LERTIVAINT_OSR_DEVICE_SCALE", "2");
    }
    if std::env::var("LERTIVAINT_OSR_SHM_MAX_BYTES").is_err() {
        let budget = lertiva_core::osr_shm::product_shm_byte_budget().max(16 * 1024 * 1024);
        cmd.env("LERTIVAINT_OSR_SHM_MAX_BYTES", budget.to_string());
    }
    cmd.env("LERTIVAINT_OSR_SHM", "1");
    if let Some(dir) = lertiva_core::osr_shm::macos_product_shm_dir() {
        cmd.env("LERTIVAINT_OSR_SHM_DIR", dir);
    }
    clamp_embedded_macos_child_sandbox_enforce(cmd);
    if std::env::var("LERTIVAINT_MACOS_SEATBELT_RENDERER").is_err() {
        cmd.env(
            "LERTIVAINT_MACOS_SEATBELT_RENDERER",
            if embedded_macos_production_sandbox_child_default() {
                "1"
            } else {
                "0"
            },
        );
    }
}

/// Apply production paint + OSR defaults to an explorer-renderer child.
pub fn apply_production_renderer_env(cmd: &mut Command) {
    if !production_renderer_enabled() {
        return;
    }
    apply_cef_sandbox_child_defaults(cmd);
    #[cfg(target_os = "macos")]
    {
        apply_macos_embedded_cef_renderer_env(cmd);
        apply_macos_bundled_renderer_dyld(cmd);
        if std::env::var("LERTIVAINT_CEF_ROOT").is_err() {
            if let Some(root) = super::macos_cef_bundle::resolve_macos_cef_bundle_root() {
                if root.join("Resources").is_dir() {
                    cmd.env("LERTIVAINT_CEF_ROOT", &root);
                }
            }
        }
        if std::env::var("LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE").is_err() {
            cmd.env("LERTIVAINT_CEF_BROWSER_SKIP_EXECUTE", "1");
        }
    }
    for key in PASSTHROUGH {
        if let Ok(v) = std::env::var(key) {
            cmd.env(key, v);
        }
    }
    #[cfg(target_os = "macos")]
    if macos_embedded_cef_bundle_child() {
        clamp_embedded_macos_child_osr_e2e_leaks(cmd);
    }
    let paint = resolve_production_paint_backend();
    cmd.env("LERTIVAINT_PAINT_BACKEND", &paint);
    if std::env::var("LERTIVAINT_OSR_SHM").is_err() {
        cmd.env("LERTIVAINT_OSR_SHM", "1");
    }
    #[cfg(target_os = "macos")]
    let skip_heavy_profile = macos_embedded_cef_bundle_child();
    #[cfg(not(target_os = "macos"))]
    let skip_heavy_profile = false;
    if !skip_heavy_profile {
        apply_production_renderer_profile(cmd);
    }
    lertiva_core::devtools::apply_remote_debugging_env(cmd);
    #[cfg(target_os = "macos")]
    if macos_embedded_cef_bundle_child() {
        apply_macos_embedded_cef_renderer_env(cmd);
        clamp_embedded_macos_child_sandbox_enforce(cmd);
    }
}

/// Non-production renderer children still get site isolation flags when enforcement is on.
pub fn apply_sandbox_renderer_env(cmd: &mut Command) {
    if sandbox_enforcement_enabled() {
        apply_cef_sandbox_child_defaults(cmd);
    }
}

pub fn production_renderer_profile_applied() -> Option<String> {
    std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE_APPLIED").ok()
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct ProductionRendererProfileStatus {
    pub profile: String,
    pub catalog_match: bool,
    pub osr_e2e_metrics: bool,
}

pub fn production_renderer_profile_status() -> ProductionRendererProfileStatus {
    let profile = effective_production_renderer_profile();
    let catalog_match = production_renderer_profile_catalog()
        .iter()
        .any(|(id, _)| *id == profile.as_str());
    ProductionRendererProfileStatus {
        profile,
        catalog_match,
        osr_e2e_metrics: lertiva_core::osr_e2e_metrics::osr_e2e_metrics_enabled(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn production_selects_cef_embed_when_shim_set() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER", "1");
        std::env::set_var("LERTIVAINT_CEF_SHIM_PATH", "/tmp/liblertiva_cef_osr.so");
        std::env::remove_var("LERTIVAINT_PRODUCTION_PAINT_BACKEND");
        std::env::remove_var("LERTIVAINT_CEF_ROOT");
        assert_eq!(resolve_production_paint_backend(), "cef-embed");
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER");
        std::env::remove_var("LERTIVAINT_CEF_SHIM_PATH");
    }

    #[test]
    fn production_profile_osr_e2e_presets() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER", "1");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", "osr-e2e");
        let mut cmd = Command::new("echo");
        apply_production_renderer_env(&mut cmd);
        assert_eq!(
            cmd.get_envs()
                .find(|(k, _)| *k == "LERTIVAINT_CEF_SCM_WGPU_E2E")
                .and_then(|(_, v)| v)
                .and_then(|v| v.to_str()),
            Some("1")
        );
        assert_eq!(
            cmd.get_envs()
                .find(|(k, _)| *k == "LERTIVAINT_PRODUCTION_RENDERER_PROFILE_APPLIED")
                .and_then(|(_, v)| v)
                .and_then(|v| v.to_str()),
            Some("osr-e2e")
        );
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER");
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE");
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn embedded_macos_child_env_overrides_parent_osr_e2e_leaks() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER", "1");
        std::env::set_var("LERTIVAINT_CEF_EMBEDDED_IN_APP", "1");
        std::env::set_var("LERTIVAINT_OSR_GPU", "1");
        std::env::set_var("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE", "1");
        let mut cmd = Command::new("echo");
        apply_production_renderer_env(&mut cmd);
        assert_eq!(
            cmd.get_envs()
                .find(|(k, _)| *k == "LERTIVAINT_OSR_GPU")
                .and_then(|(_, v)| v)
                .and_then(|v| v.to_str()),
            Some("0")
        );
        assert_eq!(
            cmd.get_envs()
                .find(|(k, _)| *k == "LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE")
                .and_then(|(_, v)| v)
                .and_then(|v| v.to_str()),
            Some("0")
        );
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER");
        std::env::remove_var("LERTIVAINT_CEF_EMBEDDED_IN_APP");
        std::env::remove_var("LERTIVAINT_OSR_GPU");
        std::env::remove_var("LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE");
    }

    #[test]
    fn production_profile_status_reports_catalog() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", "store-sigv4");
        let st = production_renderer_profile_status();
        assert_eq!(st.profile, "store-sigv4");
        assert!(st.catalog_match);
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE");
    }

    #[test]
    fn staging_deploy_env_infers_osr_e2e_without_explicit_profile() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER", "1");
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE");
        std::env::remove_var("LERTIVAINT_DEPLOY_RENDERER_PROFILE");
        std::env::set_var("LERTIVAINT_DEPLOY_ENV", "staging");
        assert_eq!(effective_production_renderer_profile(), "osr-e2e");
        let mut cmd = Command::new("echo");
        apply_production_renderer_env(&mut cmd);
        assert_eq!(
            cmd.get_envs()
                .find(|(k, _)| *k == "LERTIVAINT_TAURI_WGPU_EXTERNAL_TEXTURE")
                .and_then(|(_, v)| v)
                .and_then(|v| v.to_str()),
            Some("1")
        );
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER");
        std::env::remove_var("LERTIVAINT_DEPLOY_ENV");
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn cpf1_motor_r5_bundled_child_no_dyld_framework_inject() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_CEF_EMBEDDED_IN_APP", "1");
        let mut cmd = Command::new("echo");
        apply_macos_bundled_renderer_dyld(&mut cmd);
        let injects_fw = cmd
            .get_envs()
            .any(|(k, v)| k == "DYLD_FRAMEWORK_PATH" && v.is_some());
        assert!(
            !injects_fw,
            "bundled renderer must not inject DYLD_FRAMEWORK_PATH (cef_load_library)"
        );
        std::env::remove_var("LERTIVAINT_CEF_EMBEDDED_IN_APP");
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn embedded_macos_beta_disables_seatbelt_on_child() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_MACOS_DESKTOP_BETA", "1");
        std::env::remove_var("LERTIVAINT_MACOS_SEATBELT_RENDERER");
        let mut cmd = Command::new("echo");
        apply_macos_seatbelt_renderer_default(&mut cmd);
        assert_eq!(
            cmd.get_envs()
                .find(|(k, _)| *k == "LERTIVAINT_MACOS_SEATBELT_RENDERER")
                .and_then(|(_, v)| v)
                .and_then(|v| v.to_str()),
            Some("0")
        );
        std::env::remove_var("LERTIVAINT_MACOS_DESKTOP_BETA");
    }

    #[test]
    fn production_profile_store_sigv4_presets() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER", "1");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", "store-sigv4");
        let mut cmd = Command::new("echo");
        apply_production_renderer_env(&mut cmd);
        assert_eq!(
            cmd.get_envs()
                .find(|(k, _)| *k == "LERTIVAINT_OBJECT_STORE_SIGV4")
                .and_then(|(_, v)| v)
                .and_then(|v| v.to_str()),
            Some("1")
        );
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER");
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE");
    }
}
