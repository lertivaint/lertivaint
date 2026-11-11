//! Stable capability surface for Faz 4 integrations (`lertiva://` handlers).

use serde::{Deserialize, Serialize};

/// Integration entry points (stubs until Faz 4).
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BridgeCapability {
    ZipPreview,
    ArcBookmarks,
    PageEditor,
}

#[derive(Clone, Debug, Default)]
pub struct CapabilityRegistry {
    enabled: Vec<BridgeCapability>,
}

impl CapabilityRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enable(&mut self, cap: BridgeCapability) {
        if !self.enabled.contains(&cap) {
            self.enabled.push(cap);
        }
    }

    pub fn is_enabled(&self, cap: BridgeCapability) -> bool {
        self.enabled.contains(&cap)
    }

    pub fn list(&self) -> &[BridgeCapability] {
        &self.enabled
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry_tracks_caps() {
        let mut r = CapabilityRegistry::new();
        assert!(!r.is_enabled(BridgeCapability::ZipPreview));
        r.enable(BridgeCapability::ZipPreview);
        assert!(r.is_enabled(BridgeCapability::ZipPreview));
    }
}
