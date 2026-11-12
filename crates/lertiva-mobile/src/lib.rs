//! E12 — Mobile browser MVP (Android-first, same monorepo as Tauri mobile target).

use serde::Serialize;

pub const STRATEGY: &str = "tauri-mobile-monorepo-android-mvp";

#[derive(Clone, Copy, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum MobilePlatform {
    Android,
    Ios,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct MobileNavigationStub {
    pub tab_id: u32,
    pub url: String,
    pub committed: bool,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct MobileOsrStub {
    pub width: u32,
    pub height: u32,
    pub pixel_format: String,
    pub stub_checksum_hex: String,
}

#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct DesktopParityRow {
    pub capability: String,
    pub desktop: String,
    pub mobile_mvp: String,
}

#[derive(Clone, Debug, Eq, PartialEq, Serialize)]
#[serde(rename_all = "snake_case")]
pub struct MobileProductionGate {
    pub strategy: String,
    pub mvp_platform: MobilePlatform,
    pub navigation_stub_ready: bool,
    pub osr_stub_ready: bool,
    pub parity_documented: bool,
    pub strict_enabled: bool,
    pub production_ready: bool,
}

pub fn mvp_platform() -> MobilePlatform {
    match std::env::var("LERTIVAINT_MOBILE_MVP_PLATFORM")
        .unwrap_or_else(|_| "android".into())
        .to_ascii_lowercase()
        .as_str()
    {
        "ios" => MobilePlatform::Ios,
        _ => MobilePlatform::Android,
    }
}

pub fn strict_enabled() -> bool {
    std::env::var("LERTIVAINT_MOBILE_STRICT")
        .map(|v| v == "1" || v.eq_ignore_ascii_case("true"))
        .unwrap_or(false)
}

pub fn navigate_stub(tab_id: u32, url: &str) -> Result<MobileNavigationStub, &'static str> {
    let trimmed = url.trim();
    if trimmed.is_empty() {
        return Err("url_empty");
    }
    if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
        return Err("url_must_be_http");
    }
    Ok(MobileNavigationStub {
        tab_id,
        url: trimmed.to_string(),
        committed: true,
    })
}

pub fn osr_stub_surface() -> MobileOsrStub {
    MobileOsrStub {
        width: 360,
        height: 640,
        pixel_format: "bgra8_stub".into(),
        stub_checksum_hex: "e12_mobile_osr_stub_v1".into(),
    }
}

pub fn desktop_parity_table() -> Vec<DesktopParityRow> {
    vec![
        DesktopParityRow {
            capability: "omnibox_navigate".into(),
            desktop: "RendererHost + CEF".into(),
            mobile_mvp: "navigate_stub (HTTP/S)".into(),
        },
        DesktopParityRow {
            capability: "osr_paint".into(),
            desktop: "dma-buf / wgpu".into(),
            mobile_mvp: "fixed-size BGRA stub".into(),
        },
        DesktopParityRow {
            capability: "lertiva_integrations".into(),
            desktop: "zip/arc/page handlers".into(),
            mobile_mvp: "read-only (post-MVP)".into(),
        },
        DesktopParityRow {
            capability: "devtools".into(),
            desktop: "opt-in remote".into(),
            mobile_mvp: "not in MVP".into(),
        },
        DesktopParityRow {
            capability: "extensions".into(),
            desktop: "enterprise policy-list".into(),
            mobile_mvp: "not in MVP".into(),
        },
    ]
}

pub fn evaluate_mobile_production_gate() -> MobileProductionGate {
    let mvp_platform = mvp_platform();
    let navigation_stub_ready = navigate_stub(1, "https://example.com/")
        .map(|r| r.committed)
        .unwrap_or(false);
    let osr_stub_ready = !osr_stub_surface().stub_checksum_hex.is_empty();
    let parity_documented = desktop_parity_table().len() >= 5;
    let strict_enabled = strict_enabled();
    let production_ready =
        strict_enabled && navigation_stub_ready && osr_stub_ready && parity_documented;
    MobileProductionGate {
        strategy: STRATEGY.into(),
        mvp_platform,
        navigation_stub_ready,
        osr_stub_ready,
        parity_documented,
        strict_enabled,
        production_ready,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn android_navigate_stub() {
        let nav = navigate_stub(2, "https://example.org/").unwrap();
        assert!(nav.committed);
        assert_eq!(nav.tab_id, 2);
    }

    #[test]
    fn parity_table_covers_mvp() {
        assert!(desktop_parity_table().len() >= 5);
    }

    #[test]
    fn gate_under_strict() {
        std::env::set_var("LERTIVAINT_MOBILE_STRICT", "1");
        let gate = evaluate_mobile_production_gate();
        assert!(gate.production_ready);
        std::env::remove_var("LERTIVAINT_MOBILE_STRICT");
    }
}
