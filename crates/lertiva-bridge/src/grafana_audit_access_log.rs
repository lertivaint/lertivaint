//! Ship bucket access logs for the compliance audit prefix to object store.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditAccessLogShipStatus {
    pub ship_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub log_prefix: &'static str,
    pub env_ship_key: &'static str,
}

pub fn grafana_audit_access_log_ship_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_access_log_ship_status() -> GrafanaAuditAccessLogShipStatus {
    GrafanaAuditAccessLogShipStatus {
        ship_script: "scripts/ship-grafana-audit-access-log.mjs",
        verify_script: "scripts/verify-grafana-audit-access-log-ship.mjs",
        doc_path: "docs/deploy/grafana-audit-access-log-ship.md",
        example_path: "docs/deploy/grafana-audit-access-log-ship.example.json",
        log_prefix: "access-logs/compliance/",
        env_ship_key: "LERTIVAINT_GRAFANA_AUDIT_ACCESS_LOG_SHIP",
    }
}
