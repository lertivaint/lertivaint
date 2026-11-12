//! Notify when audit inventory delivery marker exceeds stale threshold.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditInventoryDeliveryStaleNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_inventory_delivery_stale_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_inventory_delivery_stale_notify_status(
) -> GrafanaAuditInventoryDeliveryStaleNotifyStatus {
    GrafanaAuditInventoryDeliveryStaleNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-inventory-delivery-stale.mjs",
        verify_script: "scripts/verify-grafana-audit-inventory-delivery-stale-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-inventory-delivery-stale-notify.md",
        example_path: "docs/deploy/grafana-audit-inventory-delivery-stale-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_STALE_NOTIFY",
    }
}
