//! Grafana Cloud dashboard export spike (`LERTIVAINT_GRAFANA_CLOUD_EXPORT`).

#[derive(Debug, Clone, serde::Serialize)]
pub struct GrafanaCloudExportHint {
    pub dashboard_path: &'static str,
    pub prometheus_scrape_path: &'static str,
    pub stack_slug: Option<String>,
    pub remote_write_url: Option<String>,
}

pub fn grafana_cloud_export_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_CLOUD_EXPORT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_cloud_export_hint() -> GrafanaCloudExportHint {
    GrafanaCloudExportHint {
        dashboard_path: "docs/grafana/osr-e2e-dashboard.json",
        prometheus_scrape_path: "/v1/metrics/prometheus",
        stack_slug: std::env::var("LERTIVAINT_GRAFANA_CLOUD_STACK").ok(),
        remote_write_url: std::env::var("LERTIVAINT_GRAFANA_CLOUD_PROM_URL").ok(),
    }
}
