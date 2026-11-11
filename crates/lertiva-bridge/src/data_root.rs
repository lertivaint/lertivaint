//! Safe path resolution under integration data root.

use std::path::{Path, PathBuf};

pub fn integration_data_root() -> PathBuf {
    std::env::var("LERTIVAINT_DATA_ROOT")
        .map(PathBuf::from)
        .unwrap_or_else(|_| {
            PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../testdata/integrations")
        })
}

/// Join `relative` under `root` and reject path traversal.
pub fn resolve_under_root(root: &Path, relative: &str) -> Result<PathBuf, String> {
    let clean = relative.trim_start_matches('/').replace('\\', "/");
    if clean.contains("..") {
        return Err("path traversal rejected".into());
    }
    let joined = root.join(clean);
    if !joined.is_file() && !joined.is_dir() {
        return Err(format!("not found: {}", joined.display()));
    }
    let canonical = joined
        .canonicalize()
        .map_err(|e| format!("canonicalize failed: {e}"))?;
    let root_canon = root.canonicalize().unwrap_or_else(|_| root.to_path_buf());
    if !canonical.starts_with(&root_canon) {
        return Err("path escapes data root".into());
    }
    Ok(canonical)
}
