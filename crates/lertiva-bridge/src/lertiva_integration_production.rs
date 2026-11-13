//! E6 — Lertiva Zip/Arc/Page production gate + object store presign readiness.

#[path = "lertiva_integration_depth.rs"]
mod lertiva_integration_depth;

pub use lertiva_integration_depth::{
    c6_lertiva_depth_competitor_gate, lertiva_integration_depth_host_status,
    LertivaIntegrationDepthHostStatus,
};

use crate::object_store;
use serde::Serialize;

fn env_on(name: &str) -> bool {
    std::env::var(name).map(|v| v == "1" || v.eq_ignore_ascii_case("true")) == Ok(true)
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct LertivaProductionGate {
    pub integration_server_auth: bool,
    pub zip_arc_page_registered: bool,
    pub object_store_presign_prod: bool,
    pub production_ready: bool,
}

pub fn integration_server_auth_configured() -> bool {
    std::env::var("LERTIVAINT_INTEGRATION_SERVER_TOKEN")
        .ok()
        .filter(|t| !t.is_empty())
        .is_some()
        || std::env::var("LERTIVAINT_MOCK_SERVER_TOKEN")
            .ok()
            .filter(|t| !t.is_empty())
            .is_some()
}

pub fn object_store_presign_prod_configured() -> bool {
    object_store::presign_enabled()
        && (env_on("LERTIVAINT_OBJECT_STORE_PRESIGN")
            || env_on("LERTIVAINT_OBJECT_STORE_S3_COMPAT")
            || env_on("LERTIVAINT_OBJECT_STORE_SIGV4"))
}

pub fn evaluate_lertiva_production_gate(zip_arc_page_registered: bool) -> LertivaProductionGate {
    let integration_server_auth = integration_server_auth_configured();
    let object_store_presign_prod = object_store_presign_prod_configured();
    let production_ready =
        integration_server_auth && zip_arc_page_registered && object_store_presign_prod;
    LertivaProductionGate {
        integration_server_auth,
        zip_arc_page_registered,
        object_store_presign_prod,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b6_presign_error_when_template_missing() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_SIGV4");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN", "1");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN_TEMPLATE");
        let err = crate::object_store::resolve_object_get_url("demo/key");
        assert!(err.is_err());
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN");
    }

    #[test]
    fn gate_requires_auth_presign_and_products() {
        let _g = crate::test_sts_env::BRIDGE_ENV_LOCK
            .lock()
            .expect("env lock");
        std::env::set_var("LERTIVAINT_INTEGRATION_SERVER_TOKEN", "test-token");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_PRESIGN", "1");
        std::env::set_var("LERTIVAINT_OBJECT_STORE_SIGV4", "1");
        let gate = evaluate_lertiva_production_gate(true);
        assert!(gate.production_ready);
        std::env::remove_var("LERTIVAINT_INTEGRATION_SERVER_TOKEN");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_PRESIGN");
        std::env::remove_var("LERTIVAINT_OBJECT_STORE_SIGV4");
    }
}
