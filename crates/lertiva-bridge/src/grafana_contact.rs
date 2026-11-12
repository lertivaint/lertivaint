//! Grafana contact point provisioning API spike (read-only plan).

#[derive(Debug, Clone, serde::Serialize)]
pub struct GrafanaContactProvisionPlan {
    pub enabled: bool,
    pub api_method: &'static str,
    pub api_path: &'static str,
    pub example_path: &'static str,
    pub provision_url: Option<String>,
    pub apply_script: &'static str,
    pub apply_ready: bool,
}

pub fn grafana_contact_api_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_CONTACT_API")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_contact_apply_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_CONTACT_APPLY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_contact_provision_plan() -> GrafanaContactProvisionPlan {
    GrafanaContactProvisionPlan {
        enabled: grafana_contact_api_enabled(),
        api_method: "POST",
        api_path: "/api/v1/provisioning/contact-points",
        example_path: "docs/grafana/contact-point-provision.example.json",
        provision_url: std::env::var("LERTIVAINT_GRAFANA_CONTACT_API_URL").ok(),
        apply_script: "scripts/apply-grafana-contact.mjs",
        apply_ready: grafana_contact_apply_enabled(),
    }
}
