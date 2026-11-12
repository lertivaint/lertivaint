//! SigV4 + E2E pipeline counters (dev spike).

use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Mutex;

static SIGV4_PRESIGN_E2E: AtomicU64 = AtomicU64::new(0);
static E2E_WIRED_SPIKE: AtomicU64 = AtomicU64::new(0);
static LAST_E2E_LABEL: Mutex<Option<String>> = Mutex::new(None);

#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct OsrE2eMetricsSnapshot {
    pub sigv4_presign_e2e_count: u64,
    pub e2e_wired_spike_count: u64,
    pub last_e2e_label: Option<String>,
}

pub fn osr_e2e_metrics_enabled() -> bool {
    std::env::var("LERTIVAINT_OSR_E2E_METRICS")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn should_record_sigv4_e2e() -> bool {
    osr_e2e_metrics_enabled() && crate::osr_dmabuf::cef_scm_wgpu_e2e_enabled()
}

pub fn record_sigv4_presign_e2e(key: &str) {
    if !should_record_sigv4_e2e() {
        return;
    }
    SIGV4_PRESIGN_E2E.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut g) = LAST_E2E_LABEL.lock() {
        *g = Some(format!("sigv4_presign_e2e:{key}"));
    }
}

pub fn record_e2e_wired_spike(label: &str) {
    if !osr_e2e_metrics_enabled() {
        return;
    }
    E2E_WIRED_SPIKE.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut g) = LAST_E2E_LABEL.lock() {
        *g = Some(label.into());
    }
}

pub fn prometheus_text() -> String {
    let snap = snapshot();
    format!(
        "# HELP lertivaint_osr_e2e_sigv4_presign_total SigV4 presign with E2E env\n\
# TYPE lertivaint_osr_e2e_sigv4_presign_total counter\n\
lertivaint_osr_e2e_sigv4_presign_total {}\n\
# HELP lertivaint_osr_e2e_wired_spike_total E2E wired GPU exports\n\
# TYPE lertivaint_osr_e2e_wired_spike_total counter\n\
lertivaint_osr_e2e_wired_spike_total {}\n",
        snap.sigv4_presign_e2e_count, snap.e2e_wired_spike_count
    )
}

pub fn snapshot() -> OsrE2eMetricsSnapshot {
    OsrE2eMetricsSnapshot {
        sigv4_presign_e2e_count: SIGV4_PRESIGN_E2E.load(Ordering::Relaxed),
        e2e_wired_spike_count: E2E_WIRED_SPIKE.load(Ordering::Relaxed),
        last_e2e_label: LAST_E2E_LABEL.lock().ok().and_then(|g| g.clone()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn metrics_record_sigv4_and_wired() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_OSR_E2E_METRICS", "1");
        std::env::set_var("LERTIVAINT_CEF_SCM_WGPU_E2E", "1");
        record_sigv4_presign_e2e("arc/demo.json");
        record_e2e_wired_spike("cef_scm_wgpu_e2e_wired_spike");
        let snap = snapshot();
        assert_eq!(snap.sigv4_presign_e2e_count, 1);
        assert_eq!(snap.e2e_wired_spike_count, 1);
        assert!(snap.last_e2e_label.is_some());
        std::env::remove_var("LERTIVAINT_OSR_E2E_METRICS");
        std::env::remove_var("LERTIVAINT_CEF_SCM_WGPU_E2E");
    }

    #[test]
    fn prometheus_text_format() {
        let _g = ENV_LOCK.lock().expect("env lock");
        std::env::set_var("LERTIVAINT_OSR_E2E_METRICS", "1");
        record_sigv4_presign_e2e("k");
        let text = prometheus_text();
        assert!(text.contains("# TYPE lertivaint_osr_e2e_sigv4_presign_total counter"));
        std::env::remove_var("LERTIVAINT_OSR_E2E_METRICS");
    }
}
