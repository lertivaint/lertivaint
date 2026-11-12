//! Production renderer subprocess environment (`LERTIVAINT_PRODUCTION_RENDERER`).

use std::process::Command;

const PASSTHROUGH: &[&str] = &[
    "LERTIVAINT_PRODUCTION_RENDERER_PROFILE",
    "LERTIVAINT_OSR_E2E_METRICS",
    "LERTIVAINT_CEF_ROOT",
    "LERTIVAINT_CEF_SHIM_PATH",
    "LERTIVAINT_CEF_SUBPROCESS_PATH",
    "LD_LIBRARY_PATH",
    "LERTIVAINT_OSR_PREVIEW_WIDTH",
    "LERTIVAINT_OSR_PREVIEW_HEIGHT",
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
    "INCIDENT_IO_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_MFA_DELETE_LOCK",
    "LERTIVAINT_BRANCH_DRIFT_ZENDUTY_WEBHOOK",
    "ZENDUTY_INTEGRATION_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_REPLICATION_LOCK",
    "LERTIVAINT_BRANCH_DRIFT_SPLUNK_HEC",
    "SPLUNK_HEC_URL",
    "SPLUNK_HEC_TOKEN",
    "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_MANIFEST",
    "LERTIVAINT_BRANCH_DRIFT_DATADOG_EVENTS",
    "DATADOG_API_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_RESTORE_POINT",
    "LERTIVAINT_BRANCH_DRIFT_NEWRELIC_EVENTS",
    "NEW_RELIC_INSERT_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_WORM_LOCK",
    "LERTIVAINT_BRANCH_DRIFT_AZURE_MONITOR",
    "AZURE_MONITOR_WEBHOOK_URL",
    "LERTIVAINT_GRAFANA_AUDIT_BUCKET_POLICY_LOCK",
    "LERTIVAINT_BRANCH_DRIFT_DYNATRACE_EVENTS",
    "DYNATRACE_API_TOKEN",
    "DYNATRACE_ENV_URL",
    "LERTIVAINT_GRAFANA_AUDIT_ENCRYPTION_DEFAULT",
    "LERTIVAINT_BRANCH_DRIFT_SUMO_LOGIC",
    "SUMO_LOGIC_HTTP_COLLECTOR_URL",
    "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_VERIFY",
    "LERTIVAINT_BRANCH_DRIFT_VICTOROPS_ROUTE",
    "VICTOROPS_ROUTING_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP",
    "LERTIVAINT_BRANCH_DRIFT_XMATTERS_ROUTE",
    "XMATTERS_API_KEY",
    "XMATTERS_BASE_URL",
    "LERTIVAINT_GRAFANA_AUDIT_MULTIPART_UPLOAD",
    "LERTIVAINT_BRANCH_DRIFT_SERVICENOW_WEBHOOK",
    "SERVICENOW_INSTANCE_URL",
    "SERVICENOW_WEBHOOK_SECRET",
    "LERTIVAINT_GRAFANA_AUDIT_CHECKSUM_MANIFEST",
    "LERTIVAINT_BRANCH_DRIFT_JIRA_ISSUE",
    "JIRA_BASE_URL",
    "JIRA_API_TOKEN",
    "LERTIVAINT_GRAFANA_AUDIT_EVENT_NOTIFY",
    "GRAFANA_AUDIT_SNS_TOPIC_ARN",
    "LERTIVAINT_BRANCH_DRIFT_LINEAR_WEBHOOK",
    "LINEAR_WEBHOOK_URL",
    "LINEAR_API_KEY",
    "LERTIVAINT_GRAFANA_AUDIT_GLACIER_RESTORE_NOTIFY",
    "GRAFANA_AUDIT_RESTORE_WEBHOOK_URL",
    "LERTIVAINT_BRANCH_DRIFT_GITLAB_ISSUE",
    "GITLAB_API_TOKEN",
    "GITLAB_PROJECT_ID",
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
    "mock".into()
}

fn apply_production_renderer_profile(cmd: &mut Command) {
    let profile = std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE").unwrap_or_default();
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

/// Apply production paint + OSR defaults to an explorer-renderer child.
pub fn apply_production_renderer_env(cmd: &mut Command) {
    if !production_renderer_enabled() {
        return;
    }
    for key in PASSTHROUGH {
        if let Ok(v) = std::env::var(key) {
            cmd.env(key, v);
        }
    }
    let paint = resolve_production_paint_backend();
    cmd.env("LERTIVAINT_PAINT_BACKEND", &paint);
    if std::env::var("LERTIVAINT_OSR_SHM").is_err() {
        cmd.env("LERTIVAINT_OSR_SHM", "1");
    }
    apply_production_renderer_profile(cmd);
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
    let profile = std::env::var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE").unwrap_or_default();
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
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn production_selects_cef_embed_when_shim_set() {
        let _g = ENV_LOCK.lock().expect("env lock");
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
        let _g = ENV_LOCK.lock().expect("env lock");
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
    fn production_profile_status_reports_catalog() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE", "store-sigv4");
        let st = production_renderer_profile_status();
        assert_eq!(st.profile, "store-sigv4");
        assert!(st.catalog_match);
        std::env::remove_var("LERTIVAINT_PRODUCTION_RENDERER_PROFILE");
    }

    #[test]
    fn production_profile_store_sigv4_presets() {
        let _g = ENV_LOCK.lock().expect("env lock");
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
