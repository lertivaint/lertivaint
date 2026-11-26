//! ADR-470 F3 — günlük arama dispatch özetleri (sorgu metni yok).

use crate::search_provider::SearchDispatchSurface;
use crate::shell_settings::SearchEngine;
use crate::{config_base_dir, ShellError};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

pub const SEARCH_DISPATCH_METRICS_CONTRACT: &str = "search-dispatch-metrics-v1";
pub const ENV_SEARCH_METRICS_DIR: &str = "LERTIVAINT_SEARCH_METRICS_DIR";
pub const ENV_SEARCH_METRICS_DISABLED: &str = "LERTIVAINT_SEARCH_METRICS";
pub const ENV_REGION_ISO: &str = "LERTIVAINT_REGION_ISO";
pub const ENV_METRICS_DAY_UTC: &str = "LERTIVAINT_SEARCH_METRICS_DAY_UTC";
pub const METRICS_RETENTION_DAYS: u64 = 90;

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct SearchDispatchEvent {
    pub provider: String,
    pub surface: String,
    pub revenue_eligible: bool,
    pub channel: String,
    pub region_iso: String,
    pub day_utc: String,
    pub count: u64,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub struct SearchDispatchDayFile {
    pub contract: String,
    pub day_utc: String,
    pub channel: String,
    pub region_iso: String,
    pub entries: Vec<SearchDispatchEvent>,
}

fn surface_id(surface: SearchDispatchSurface) -> &'static str {
    match surface {
        SearchDispatchSurface::Omnibox => "omnibox",
        SearchDispatchSurface::NewTab => "new_tab",
        SearchDispatchSurface::Suggestion => "suggestion",
    }
}

fn provider_id(engine: SearchEngine) -> &'static str {
    match engine {
        SearchEngine::Bing => "bing",
        SearchEngine::DuckDuckGo => "duck_duck_go",
        SearchEngine::DefaultHost => "default_host",
    }
}

pub fn region_iso_for_metrics() -> String {
    std::env::var(ENV_REGION_ISO)
        .ok()
        .map(|s| s.trim().to_ascii_uppercase())
        .filter(|s| s.len() == 2)
        .unwrap_or_else(|| "XX".into())
}

pub fn utc_day_string_now() -> String {
    if let Ok(d) = std::env::var(ENV_METRICS_DAY_UTC) {
        let t = d.trim();
        if !t.is_empty() {
            return t.to_string();
        }
    }
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let days = (secs / 86_400) as i64;
    let (y, m, d) = unix_days_to_ymd(days);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Howard Hinnant civil date (days since 1970-01-01 UTC).
fn unix_days_to_ymd(days: i64) -> (i32, u32, u32) {
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let y = (yoe + era * 400) as i32;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = doy - (153 * mp + 2) / 5 + 1;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    let y = if mp < 10 { y } else { y + 1 };
    (y, m as u32, d as u32)
}

pub fn metrics_dir() -> Result<PathBuf, ShellError> {
    if let Ok(custom) = std::env::var(ENV_SEARCH_METRICS_DIR) {
        let p = PathBuf::from(custom.trim());
        if !p.as_os_str().is_empty() {
            return Ok(p);
        }
    }
    Ok(config_base_dir()?.join("lertivaint").join("metrics"))
}

pub fn daily_metrics_path(day_utc: &str) -> Result<PathBuf, ShellError> {
    Ok(metrics_dir()?.join(format!("search-dispatch-{day_utc}.json")))
}

fn metrics_disabled() -> bool {
    match std::env::var(ENV_SEARCH_METRICS_DISABLED).as_deref() {
        Ok("0") | Ok("false") => false,
        Ok("1") | Ok("true") | Ok("off") => true,
        _ => false,
    }
}

pub fn record_dispatch_event(
    engine: SearchEngine,
    surface: SearchDispatchSurface,
    revenue_eligible: bool,
) {
    if metrics_disabled() {
        return;
    }
    let _ = persist_dispatch_increment(engine, surface, revenue_eligible);
}

fn persist_dispatch_increment(
    engine: SearchEngine,
    surface: SearchDispatchSurface,
    revenue_eligible: bool,
) -> Result<(), ShellError> {
    let day_utc = utc_day_string_now();
    let path = daily_metrics_path(&day_utc)?;
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let channel = lertiva_core::distribution::release_channel();
    let region_iso = region_iso_for_metrics();
    let mut file = load_day_file(&path, &day_utc, &channel, &region_iso)?;
    let provider = provider_id(engine).to_string();
    let surface_s = surface_id(surface).to_string();
    if let Some(entry) = file.entries.iter_mut().find(|e| {
        e.provider == provider
            && e.surface == surface_s
            && e.revenue_eligible == revenue_eligible
            && e.channel == channel
            && e.region_iso == region_iso
    }) {
        entry.count = entry.count.saturating_add(1);
    } else {
        file.entries.push(SearchDispatchEvent {
            provider,
            surface: surface_s,
            revenue_eligible,
            channel: channel.clone(),
            region_iso: region_iso.clone(),
            day_utc: day_utc.clone(),
            count: 1,
        });
    }
    let json = serde_json::to_string_pretty(&file).map_err(|e| ShellError::Persist(e.to_string()))?;
    fs::write(&path, format!("{json}\n"))?;
    let _ = prune_metrics_older_than(METRICS_RETENTION_DAYS);
    Ok(())
}

fn load_day_file(
    path: &Path,
    day_utc: &str,
    channel: &str,
    region_iso: &str,
) -> Result<SearchDispatchDayFile, ShellError> {
    if path.exists() {
        let raw = fs::read_to_string(path)?;
        let mut parsed: SearchDispatchDayFile = serde_json::from_str(&raw)
            .map_err(|e| ShellError::Persist(e.to_string()))?;
        if parsed.contract.is_empty() {
            parsed.contract = SEARCH_DISPATCH_METRICS_CONTRACT.into();
        }
        return Ok(parsed);
    }
    Ok(SearchDispatchDayFile {
        contract: SEARCH_DISPATCH_METRICS_CONTRACT.into(),
        day_utc: day_utc.to_string(),
        channel: channel.to_string(),
        region_iso: region_iso.to_string(),
        entries: Vec::new(),
    })
}

pub fn load_day_metrics(day_utc: &str) -> Result<SearchDispatchDayFile, ShellError> {
    let path = daily_metrics_path(day_utc)?;
    let channel = lertiva_core::distribution::release_channel();
    let region_iso = region_iso_for_metrics();
    load_day_file(&path, day_utc, &channel, &region_iso)
}

pub fn export_metrics_csv(days: &[String]) -> Result<String, ShellError> {
    let mut lines = vec![
        "day_utc,provider,surface,revenue_eligible,channel,region_iso,count".to_string(),
    ];
    for day in days {
        let file = load_day_metrics(day)?;
        for e in file.entries {
            lines.push(format!(
                "{},{},{},{},{},{},{}",
                e.day_utc,
                e.provider,
                e.surface,
                e.revenue_eligible,
                e.channel,
                e.region_iso,
                e.count
            ));
        }
    }
    Ok(lines.join("\n"))
}

pub fn list_metric_day_files() -> Result<Vec<String>, ShellError> {
    let dir = metrics_dir()?;
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut days = Vec::new();
    for ent in fs::read_dir(dir)? {
        let Ok(ent) = ent else { continue };
        let name = ent.file_name().to_string_lossy().into_owned();
        let Some(day) = name.strip_prefix("search-dispatch-").and_then(|s| s.strip_suffix(".json"))
        else {
            continue;
        };
        days.push(day.to_string());
    }
    days.sort();
    Ok(days)
}

pub fn prune_metrics_older_than(retention_days: u64) -> Result<u32, ShellError> {
    let dir = metrics_dir()?;
    if !dir.is_dir() {
        return Ok(0);
    }
    let today_secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    let today_days = today_secs / 86_400;
    let mut removed = 0u32;
    for ent in fs::read_dir(&dir)? {
        let Ok(ent) = ent else { continue };
        let name = ent.file_name().to_string_lossy().into_owned();
        let Some(day_s) = name.strip_prefix("search-dispatch-").and_then(|s| s.strip_suffix(".json"))
        else {
            continue;
        };
        let Ok((y, m, d)) = parse_ymd(day_s) else {
            continue;
        };
        let file_days = ymd_to_unix_days(y, m, d);
        if today_days.saturating_sub(file_days) > retention_days {
            fs::remove_file(ent.path())?;
            removed += 1;
        }
    }
    Ok(removed)
}

fn parse_ymd(s: &str) -> Result<(i64, u32, u32), ShellError> {
    let mut parts = s.split('-');
    let y: i64 = parts
        .next()
        .ok_or_else(|| ShellError::Persist("bad day".into()))?
        .parse()
        .map_err(|e: std::num::ParseIntError| ShellError::Persist(e.to_string()))?;
    let m: u32 = parts
        .next()
        .ok_or_else(|| ShellError::Persist("bad day".into()))?
        .parse()
        .map_err(|e: std::num::ParseIntError| ShellError::Persist(e.to_string()))?;
    let d: u32 = parts
        .next()
        .ok_or_else(|| ShellError::Persist("bad day".into()))?
        .parse()
        .map_err(|e: std::num::ParseIntError| ShellError::Persist(e.to_string()))?;
    Ok((y, m, d))
}

fn ymd_to_unix_days(y: i64, m: u32, d: u32) -> u64 {
    let mut y = y;
    let mut m = m as i64;
    if m <= 2 {
        y -= 1;
        m += 12;
    }
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let doy = (153 * (m - 3) + 2) / 5 + d as i64 - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    days.max(0) as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    static TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn utc_day_format_known_epoch() {
        let (y, m, d) = unix_days_to_ymd(0);
        assert_eq!((y, m, d), (1970, 1, 1));
    }

    #[test]
    fn persist_increment_roundtrip() {
        let _guard = TEST_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!("lertiva-metrics-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        unsafe { std::env::set_var(ENV_SEARCH_METRICS_DIR, dir.to_string_lossy().as_ref()) };
        unsafe { std::env::set_var(ENV_METRICS_DAY_UTC, "2026-11-26") };
        unsafe { std::env::remove_var(ENV_SEARCH_METRICS_DISABLED) };
        record_dispatch_event(
            SearchEngine::Bing,
            SearchDispatchSurface::Omnibox,
            false,
        );
        record_dispatch_event(
            SearchEngine::Bing,
            SearchDispatchSurface::Omnibox,
            false,
        );
        let file = load_day_metrics("2026-11-26").unwrap();
        assert_eq!(file.entries.len(), 1);
        assert_eq!(file.entries[0].count, 2);
        assert_eq!(file.entries[0].provider, "bing");
        let csv = export_metrics_csv(&["2026-11-26".into()]).unwrap();
        assert!(csv.contains("2026-11-26,bing,omnibox,false"));
        let _ = fs::remove_dir_all(&dir);
        unsafe {
            std::env::remove_var(ENV_SEARCH_METRICS_DIR);
            std::env::remove_var(ENV_METRICS_DAY_UTC);
        }
    }
}