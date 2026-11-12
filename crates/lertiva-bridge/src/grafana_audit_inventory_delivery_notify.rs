//! Notify when S3 inventory delivery completes for compliance audit bucket.

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct GrafanaAuditInventoryDeliveryNotifyStatus {
    pub notify_script: &'static str,
    pub verify_script: &'static str,
    pub doc_path: &'static str,
    pub example_path: &'static str,
    pub object_key: &'static str,
    pub env_notify_key: &'static str,
}

pub fn grafana_audit_inventory_delivery_notify_enabled() -> bool {
    std::env::var("LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_NOTIFY")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn grafana_audit_inventory_delivery_notify_status() -> GrafanaAuditInventoryDeliveryNotifyStatus
{
    GrafanaAuditInventoryDeliveryNotifyStatus {
        notify_script: "scripts/notify-grafana-audit-inventory-delivery.mjs",
        verify_script: "scripts/verify-grafana-audit-inventory-delivery-notify.mjs",
        doc_path: "docs/deploy/grafana-audit-inventory-delivery-notify.md",
        example_path: "docs/deploy/grafana-audit-inventory-delivery-notify.example.json",
        object_key: "compliance/grafana-apply-audit.jsonl",
        env_notify_key: "LERTIVAINT_GRAFANA_AUDIT_INVENTORY_DELIVERY_NOTIFY",
    }
}
