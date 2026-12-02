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

impl RendererProcessId {
    /// Numeric identifier for IPC/status surfaces that need a stable renderer id.
    pub fn get(self) -> u32 {
        self.0
    }
}

/// Lifecycle state of a logical renderer slot.
///
/// This is bookkeeping only; it does not start or stop an operating-system process.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RendererProcessState {
    Starting,
    Running,
    Stopping,
    Stopped,
    Failed,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, thiserror::Error)]
pub enum ProcessLifecycleError {
    #[error("renderer process id is unknown")]
    UnknownRenderer,
    #[error("invalid renderer lifecycle transition: {from:?} -> {to:?}")]
    InvalidTransition {
        from: RendererProcessState,
        to: RendererProcessState,
    },
}

/// Assigns one logical renderer slot per site (target architecture).
#[derive(Clone, Debug, Default)]
pub struct ProcessSupervisor {
    next_id: u32,
    site_to_process: HashMap<SiteKey, RendererProcessId>,
    renderer_states: HashMap<RendererProcessId, RendererProcessState>,
}

impl ProcessSupervisor {
    pub fn new() -> Self {
        Self::default()
    }

    /// Returns the existing renderer id or allocates a new slot in `Starting` state.
    pub fn ensure_renderer_for_site(&mut self, site: &SiteKey) -> RendererProcessId {
        if let Some(id) = self.site_to_process.get(site) {
            return *id;
        }
        self.next_id += 1;
        let id = RendererProcessId(self.next_id);
        self.site_to_process.insert(site.clone(), id);
        self.renderer_states
            .insert(id, RendererProcessState::Starting);
        id
    }

    /// Returns the renderer currently assigned to a site, if its slot is active.
    /// Terminal (`Stopped`/`Failed`) slots are deliberately not returned so callers
    /// can distinguish a live assignment from historical lifecycle state.
    pub fn renderer_for_site(&self, site: &SiteKey) -> Option<RendererProcessId> {
        self.site_to_process.get(site).copied()
    }

    /// Returns the last known lifecycle state, including for stopped/failed slots.
    pub fn renderer_state(&self, id: RendererProcessId) -> Option<RendererProcessState> {
        self.renderer_states.get(&id).copied()
    }

    pub fn mark_running(
        &mut self,
        id: RendererProcessId,
    ) -> Result<(), ProcessLifecycleError> {
        self.transition_renderer(id, RendererProcessState::Running)
    }

    pub fn begin_stopping(
        &mut self,
        id: RendererProcessId,
    ) -> Result<(), ProcessLifecycleError> {
        self.transition_renderer(id, RendererProcessState::Stopping)
    }

    pub fn mark_stopped(
        &mut self,
        id: RendererProcessId,
    ) -> Result<(), ProcessLifecycleError> {
        self.transition_renderer(id, RendererProcessState::Stopped)
    }

    /// Marks a renderer as crashed/failed and releases its site's active slot.
    pub fn mark_failed(
        &mut self,
        id: RendererProcessId,
    ) -> Result<(), ProcessLifecycleError> {
        self.transition_renderer(id, RendererProcessState::Failed)
    }

    fn transition_renderer(
        &mut self,
        id: RendererProcessId,
        next: RendererProcessState,
    ) -> Result<(), ProcessLifecycleError> {
        let current = self
            .renderer_states
            .get(&id)
            .copied()
            .ok_or(ProcessLifecycleError::UnknownRenderer)?;
        let allowed = matches!(
            (current, next),
            (RendererProcessState::Starting, RendererProcessState::Running)
                | (RendererProcessState::Starting, RendererProcessState::Stopping)
                | (RendererProcessState::Starting, RendererProcessState::Stopped)
                | (RendererProcessState::Starting, RendererProcessState::Failed)
                | (RendererProcessState::Running, RendererProcessState::Stopping)
                | (RendererProcessState::Running, RendererProcessState::Failed)
                | (RendererProcessState::Stopping, RendererProcessState::Stopped)
                | (RendererProcessState::Stopping, RendererProcessState::Failed)
        );
        if !allowed {
            return Err(ProcessLifecycleError::InvalidTransition {
                from: current,
                to: next,
            });
        }

        self.renderer_states.insert(id, next);
        if matches!(next, RendererProcessState::Stopped | RendererProcessState::Failed) {
            self.site_to_process.retain(|_, active_id| *active_id != id);
        }
        Ok(())
    }

    /// Number of sites with an active (non-terminal) renderer slot.
    pub fn process_count(&self) -> usize {
        self.site_to_process.len()
    }
}

/// CPF-5R-2 — site-per-process target architecture gate (unit test aligned).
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
        assert_eq!(sup.renderer_for_site(&k), Some(p1));
        assert_eq!(sup.renderer_state(p1), Some(RendererProcessState::Starting));
    }

    #[test]
    fn renderer_lifecycle_transitions_to_stopped() {
        let mut sup = ProcessSupervisor::new();
        let site = SiteKey::from_host("example.com");
        let id = sup.ensure_renderer_for_site(&site);

        sup.mark_running(id).unwrap();
        assert_eq!(sup.renderer_state(id), Some(RendererProcessState::Running));
        sup.begin_stopping(id).unwrap();
        sup.mark_stopped(id).unwrap();

        assert_eq!(sup.renderer_state(id), Some(RendererProcessState::Stopped));
        assert_eq!(sup.renderer_for_site(&site), None);
        assert_eq!(sup.process_count(), 0);
    }

    #[test]
    fn failed_renderer_releases_site_slot_for_restart() {
        let mut sup = ProcessSupervisor::new();
        let site = SiteKey::from_host("example.com");
        let crashed_id = sup.ensure_renderer_for_site(&site);
        sup.mark_running(crashed_id).unwrap();
        sup.mark_failed(crashed_id).unwrap();

        assert_eq!(sup.renderer_state(crashed_id), Some(RendererProcessState::Failed));
        assert_eq!(sup.renderer_for_site(&site), None);
        assert_eq!(sup.process_count(), 0);

        let restarted_id = sup.ensure_renderer_for_site(&site);
        assert_ne!(crashed_id, restarted_id);
        assert_eq!(sup.renderer_for_site(&site), Some(restarted_id));
        assert_eq!(sup.renderer_state(restarted_id), Some(RendererProcessState::Starting));
        assert_eq!(sup.process_count(), 1);
    }

    #[test]
    fn rejects_invalid_lifecycle_transition() {
        let mut sup = ProcessSupervisor::new();
        let id = sup.ensure_renderer_for_site(&SiteKey::from_host("example.com"));
        sup.mark_running(id).unwrap();
        sup.mark_failed(id).unwrap();

        assert_eq!(
            sup.mark_running(id),
            Err(ProcessLifecycleError::InvalidTransition {
                from: RendererProcessState::Failed,
                to: RendererProcessState::Running,
            })
        );
    }

    #[test]
    fn unknown_renderer_cannot_transition() {
        let mut sup = ProcessSupervisor::new();
        assert_eq!(
            sup.mark_running(RendererProcessId(42)),
            Err(ProcessLifecycleError::UnknownRenderer)
        );
    }

    #[test]
    fn cpf5r2_site_per_process_model_gate() {
        assert!(super::site_per_process_model_ready());
    }
}
