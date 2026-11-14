//! S22 — site başına yakınlaştırma hafızası (Chrome paritesi).

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct SiteZoomStore {
    #[serde(default)]
    entries: HashMap<String, f32>,
}

impl SiteZoomStore {
    pub fn get(&self, origin: &str) -> Option<f32> {
        self.entries.get(origin).copied().map(|z| z.clamp(0.5, 3.0))
    }

    pub fn set(&mut self, origin: impl Into<String>, factor: f32) {
        if factor.is_finite() {
            self.entries.insert(origin.into(), factor.clamp(0.5, 3.0));
        }
    }

    pub fn entries(&self) -> &HashMap<String, f32> {
        &self.entries
    }

    pub fn from_entries(entries: HashMap<String, f32>) -> Self {
        let mut store = Self::default();
        for (k, v) in entries {
            store.set(k, v);
        }
        store
    }

    /// S24 — ayar kapatıldığında saklanan site zoom verisini sil.
    pub fn clear(&mut self) {
        self.entries.clear();
    }
}
