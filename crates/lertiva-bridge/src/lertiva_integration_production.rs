//! E6 — Lertiva Zip/Arc/Page production gate + object store presign readiness.

use crate::object_store;
use serde::Serialize;

const CPF11_ROUNDTRIP_FIXTURE_JSON: &str =
    include_str!("../../../testdata/lertiva/cpf11-roundtrip-fixture.json");

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Cpf11RoundtripFixture {
    pub deep_link_scheme: String,
    pub products: Vec<String>,
    pub required_handler_count: usize,
    pub panel_id: String,
}

pub fn cpf11_roundtrip_fixture() -> Option<Cpf11RoundtripFixture> {
    let v: serde_json::Value = serde_json::from_str(CPF11_ROUNDTRIP_FIXTURE_JSON).ok()?;
    let products = v
        .get("products")?
        .as_array()?
        .iter()
        .filter_map(|p| p.as_str().map(String::from))
        .collect();
    Some(Cpf11RoundtripFixture {
        deep_link_scheme: v.get("deep_link_scheme")?.as_str()?.to_string(),
        products,
        required_handler_count: v.get("required_handler_count")?.as_u64()? as usize,
        panel_id: v.get("panel_id")?.as_str()?.to_string(),
    })
}

fn cpf11_has_zip_arc_page(products: &[String]) -> bool {
    ["zip", "arc", "page"]
        .iter()
        .all(|need| products.iter().any(|p| p == need))
}

pub fn cpf11_zip_arc_page_contract_ready() -> bool {
    cpf11_roundtrip_fixture().is_some_and(|fx| {
        fx.deep_link_scheme == "lertiva"
            && fx.required_handler_count >= 3
            && cpf11_has_zip_arc_page(&fx.products)
            && fx.panel_id == "integration-presign-banner"
    })
}

pub fn cpf11_handlers_satisfied(registered_count: usize) -> bool {
    cpf11_roundtrip_fixture()
        .map(|fx| registered_count >= fx.required_handler_count)
        .unwrap_or(false)
}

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

    #[test]
    fn cpf11_roundtrip_fixture_parses() {
        let fx = cpf11_roundtrip_fixture().expect("fixture");
        assert_eq!(fx.products.len(), 3);
        assert!(cpf11_zip_arc_page_contract_ready());
        assert!(!cpf11_handlers_satisfied(2));
        assert!(cpf11_handlers_satisfied(3));
    }
}
