use serde::Deserialize;
use sha2::{Digest, Sha256};
use thiserror::Error;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExtensionManifest {
    pub id: String,
    pub version: String,
    pub api: String,
    pub capabilities: Vec<String>,
    pub rules_file: String,
    pub rules_sha256_hex: String,
    #[serde(default)]
    pub sideload: bool,
    #[serde(default)]
    pub store: bool,
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum SignatureError {
    #[error("digest mismatch")]
    DigestMismatch,
    #[error("invalid hex digest")]
    InvalidHex,
}

pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(bytes);
    format!("{:x}", hasher.finalize())
}

pub fn verify_rules_digest(rules_bytes: &[u8], expected_hex: &str) -> Result<(), SignatureError> {
    if expected_hex.len() != 64 || !expected_hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return Err(SignatureError::InvalidHex);
    }
    let actual = sha256_hex(rules_bytes);
    if actual.eq_ignore_ascii_case(expected_hex) {
        Ok(())
    } else {
        Err(SignatureError::DigestMismatch)
    }
}
