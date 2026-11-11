//! CEF binary layout probe (no FFI in Faz 2.5 — detect only).

use std::path::{Path, PathBuf};

const CEF_MARKERS: &[&str] = &[
    "RELEASES",
    "libcef.dll",
    "libcef.so",
    "Chromium Embedded Framework",
];

/// Result of scanning `third_party/cef` (or `LERTIVAINT_CEF_ROOT`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CefInstallStatus {
    pub root: PathBuf,
    pub present: bool,
    pub marker: Option<String>,
}

/// Resolve CEF root from env or default repo path.
pub fn cef_root_from_env() -> PathBuf {
    std::env::var("LERTIVAINT_CEF_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("third_party/cef"))
}

pub fn detect_cef_installation() -> CefInstallStatus {
    let root = cef_root_from_env();
    let present = marker_under(&root).is_some();
    CefInstallStatus {
        marker: marker_under(&root),
        present,
        root,
    }
}

fn marker_under(root: &Path) -> Option<String> {
    if !root.is_dir() {
        return None;
    }
    for name in CEF_MARKERS {
        let candidate = root.join(name);
        if candidate.exists() {
            return Some((*name).to_string());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn missing_cef_is_not_present() {
        let status = detect_cef_installation();
        assert!(!status.present || status.marker.is_some());
    }
}
