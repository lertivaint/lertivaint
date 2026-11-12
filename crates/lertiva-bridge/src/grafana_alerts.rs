//! Grafana alert notification channel spike.

#[derive(Debug, Clone, serde::Serialize)]
pub struct GrafanaAlertChannelsStatus {
    pub enabled: bool,
    pub channels: Vec<String>,
    pub rules_path: &'static str,
}

pub fn grafana_alert_channels_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_ALERT_CHANNELS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_alert_channels() -> Vec<String> {
    std::env::var("LERTIVAINT_GRAFANA_ALERT_CHANNEL")
        .ok()
        .map(|raw| {
            raw.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        })
        .unwrap_or_default()
}

pub fn grafana_alert_channels_status() -> GrafanaAlertChannelsStatus {
    GrafanaAlertChannelsStatus {
        enabled: grafana_alert_channels_enabled(),
        channels: grafana_alert_channels(),
        rules_path: "docs/grafana/osr-e2e-prometheus-alerts.yml",
    }
}
