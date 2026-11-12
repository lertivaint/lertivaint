use serde::{Deserialize, Serialize};

use crate::manifest::{verify_rules_digest, ExtensionManifest};
use crate::ENTERPRISE_API_V1;

const MANIFEST_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../extensions/builtin/policy-list/manifest.json"
));
const RULES_JSON: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../extensions/builtin/policy-list/rules.json"
));

#[derive(Clone, Debug, Eq, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PolicyListAction {
    BlockNavigation,
    AllowIntegration,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
pub struct PolicyListEntry {
    pub host: String,
    pub action: PolicyListAction,
}

#[derive(Deserialize)]
struct RulesFile {
    entries: Vec<RuleRow>,
}

#[derive(Deserialize)]
struct RuleRow {
    host: String,
    action: String,
}

fn parse_action(s: &str) -> Option<PolicyListAction> {
    match s {
        "block_navigation" => Some(PolicyListAction::BlockNavigation),
        "allow_integration" => Some(PolicyListAction::AllowIntegration),
        _ => None,
    }
}

pub fn load_manifest() -> Result<ExtensionManifest, serde_json::Error> {
    serde_json::from_str(MANIFEST_JSON)
}

pub fn builtin_signature_valid() -> bool {
    let manifest = match load_manifest() {
        Ok(m) => m,
        Err(_) => return false,
    };
    if manifest.api != ENTERPRISE_API_V1 {
        return false;
    }
    if manifest.store {
        return false;
    }
    verify_rules_digest(RULES_JSON.as_bytes(), &manifest.rules_sha256_hex).is_ok()
}

pub fn builtin_policy_list_entries() -> Vec<PolicyListEntry> {
    let manifest = match load_manifest() {
        Ok(m) => m,
        Err(_) => return Vec::new(),
    };
    if !builtin_signature_valid() {
        return Vec::new();
    }
    if manifest.id != crate::BUILTIN_POLICY_LIST_ID {
        return Vec::new();
    }
    let rules: RulesFile = match serde_json::from_str(RULES_JSON) {
        Ok(r) => r,
        Err(_) => return Vec::new(),
    };
    rules
        .entries
        .into_iter()
        .filter_map(|row| {
            parse_action(&row.action).map(|action| PolicyListEntry {
                host: row.host,
                action,
            })
        })
        .collect()
}
