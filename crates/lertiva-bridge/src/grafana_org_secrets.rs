//! Org-level GitHub Actions secrets for Grafana contact apply (spike).

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaOrgSecretsManifest {
    pub doc_path: &'static str,
    pub manifest_path: &'static str,
    pub verify_script: &'static str,
    pub secret_names: &'static [&'static str],
}

pub fn grafana_org_secrets_manifest() -> GrafanaOrgSecretsManifest {
    GrafanaOrgSecretsManifest {
        doc_path: "docs/deploy/grafana-org-secrets.md",
        manifest_path: "docs/deploy/grafana-org-secrets.manifest.json",
        verify_script: "scripts/verify-grafana-org-secrets.mjs",
        secret_names: &[
            "LERTIVAINT_GRAFANA_CONTACT_API_URL",
            "LERTIVAINT_GRAFANA_CONTACT_API_TOKEN",
        ],
    }
}
