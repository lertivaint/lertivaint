//! S6 — download shelf (shell truth; Tauri writes bytes to disk).

use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DownloadState {
    Queued,
    InProgress,
    Complete,
    Failed,
    Cancelled,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct DownloadItem {
    pub id: u32,
    pub url: String,
    pub filename: String,
    pub state: DownloadState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub path: Option<String>,
    #[serde(default)]
    pub bytes_written: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub total_bytes: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
    #[serde(default)]
    pub tab_id: u32,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DownloadShelfStatus {
    pub item_count: usize,
    pub items: Vec<DownloadItem>,
}

/// Mevcut dosya varsa `stem-N.ext` üretir (S25 / Tauri ile paylaşılan).
pub fn unique_path_in_directory(dir: &std::path::Path, filename: &str) -> std::path::PathBuf {
    let base = dir.join(filename);
    if !base.exists() {
        return base;
    }
    let stem = std::path::Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("download");
    let ext = std::path::Path::new(filename)
        .extension()
        .and_then(|s| s.to_str())
        .map(|e| format!(".{e}"))
        .unwrap_or_default();
    for n in 1..1000 {
        let candidate = dir.join(format!("{stem}-{n}{ext}"));
        if !candidate.exists() {
            return candidate;
        }
    }
    dir.join(format!("{stem}-dup{ext}"))
}

pub fn sanitize_download_filename(raw: &str, fallback_url: &str) -> String {
    let trimmed = raw.trim();
    if !trimmed.is_empty() {
        return trimmed
            .replace(['/', '\\', '\0'], "_")
            .chars()
            .take(200)
            .collect();
    }
    let path = fallback_url.split('?').next().unwrap_or(fallback_url);
    path.rsplit('/')
        .next()
        .filter(|s| !s.is_empty() && s.contains('.'))
        .map(|s| s.to_string())
        .unwrap_or_else(|| "download.bin".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn s6_download_state_serializes() {
        let item = DownloadItem {
            id: 1,
            url: "https://example.com/a".into(),
            filename: "a.bin".into(),
            state: DownloadState::Complete,
            path: Some("/tmp/a.bin".into()),
            bytes_written: 10,
            total_bytes: Some(10),
            error: None,
            tab_id: 1,
        };
        let json = serde_json::to_string(&item).expect("json");
        assert!(json.contains("complete"));
    }
}
