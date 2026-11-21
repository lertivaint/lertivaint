//! Site-per-process target model (Faz 3 — enforcement in Faz 3.5/CEF).

use std::collections::HashMap;

/// Stable key for site isolation (host-only MVP).
#[derive(Clone, Debug, Eq, PartialEq, Hash)]
pub struct SiteKey(pub String);

impl SiteKey {
    pub fn from_host(host: &str) -> Self {
        Self(host.to_ascii_lowercase())
    }
}

/// Logical renderer slot; maps 1:1 to SiteKey in site-per-process mode.
#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub struct RendererProcessId(u32);

/// Assigns one renderer process per site (target architecture).
#[derive(Clone, Debug, Default)]
pub struct ProcessSupervisor {
    next_id: u32,
    site_to_process: HashMap<SiteKey, RendererProcessId>,
}

impl ProcessSupervisor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns existing or spawns a new renderer id for `site`.
    pub fn ensure_renderer_for_site(&mut self, site: &SiteKey) -> RendererProcessId {
        if let Some(id) = self.site_to_process.get(site) {
            return *id;
        }
        self.next_id += 1;
        let id = RendererProcessId(self.next_id);
        self.site_to_process.insert(site.clone(), id);
        id
    }

    pub fn process_count(&self) -> usize {
        self.site_to_process.len()
    }
}

/// CPF-5R-2 — site-per-process hedef mimarisi kapısı (unit test ile hizalı).
pub fn site_per_process_model_ready() -> bool {
    let mut sup = ProcessSupervisor::new();
    let a = sup.ensure_renderer_for_site(&SiteKey::from_host("cpf5r2-a.test"));
    let b = sup.ensure_renderer_for_site(&SiteKey::from_host("cpf5r2-b.test"));
    a != b && sup.process_count() == 2
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn site_per_process_assigns_distinct_ids() {
        let mut sup = ProcessSupervisor::new();
        let a = sup.ensure_renderer_for_site(&SiteKey::from_host("a.example"));
        let b = sup.ensure_renderer_for_site(&SiteKey::from_host("b.example"));
        assert_ne!(a, b);
        assert_eq!(sup.process_count(), 2);
    }

    #[test]
    fn same_site_reuses_process() {
        let mut sup = ProcessSupervisor::new();
        let k = SiteKey::from_host("example.com");
        let p1 = sup.ensure_renderer_for_site(&k);
        let p2 = sup.ensure_renderer_for_site(&k);
        assert_eq!(p1, p2);
        assert_eq!(sup.process_count(), 1);
    }

    #[test]
    fn cpf5r2_site_per_process_model_gate() {
        assert!(super::site_per_process_model_ready());
    }
}
