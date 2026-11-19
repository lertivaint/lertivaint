//! UD3.2 — staged CEF Framework + arm64 subprocess helper (Tauri Resources).

use serde::{Deserialize, Serialize};
#[cfg(target_os = "macos")]
use std::path::Path;
use std::path::PathBuf;

#[derive(Clone, Debug, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub struct MacosCefBundleManifest {
    pub schema: String,
    pub arch: String,
    pub staged: bool,
    pub bundle_root: String,
    pub cef_framework_relative: String,
    pub subprocess_helper_relative: String,
    #[serde(default)]
    pub shim_dylib_relative: Option<String>,
    /// UD4.1 — CEF Framework kopyalandı mı
    #[serde(default)]
    pub cef_framework_embedded: bool,
    /// UD4.1 — bundle içi explorer-renderer
    #[serde(default)]
    pub explorer_renderer_relative: Option<String>,
    /// CEF ICU — browser .app Mach-O (NSBundle main).
    #[serde(default)]
    pub explorer_renderer_bundle_relative: Option<String>,
}

const MANIFEST_NAME: &str = "cef-bundle-manifest.json";

pub fn manifest_file_name() -> &'static str {
    MANIFEST_NAME
}

/// Resolve bundle root: explicit env → `.app` Resources → dev `dist/`.
pub fn resolve_macos_cef_bundle_root() -> Option<PathBuf> {
    if let Ok(dir) = std::env::var("LERTIVAINT_MACOS_CEF_STAGE_DIR") {
        let p = PathBuf::from(dir);
        if p.join(manifest_file_name()).is_file() {
            return Some(p);
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        if let Some(mac_os) = exe.parent().and_then(|p| p.parent()) {
            let resources = mac_os.join("Resources/macos-beta-cef-resources");
            if resources.join(manifest_file_name()).is_file() {
                return Some(resources);
            }
        }
    }
    let dev = PathBuf::from("dist/macos-beta-cef-resources");
    if dev.join(manifest_file_name()).is_file() {
        return Some(dev);
    }
    None
}

pub fn load_macos_cef_bundle_manifest() -> Option<MacosCefBundleManifest> {
    let root = resolve_macos_cef_bundle_root()?;
    let raw = std::fs::read_to_string(root.join(manifest_file_name())).ok()?;
    serde_json::from_str(&raw).ok()
}

#[cfg(target_os = "macos")]
const MACOS_CEF_SUBPROCESS_FALLBACKS: &[&str] = &[
    "Frameworks/Lertivaint Explorer Renderer Helper.app/Contents/MacOS/Lertivaint Explorer Renderer Helper",
    "Frameworks/Lertivaint Explorer Helper.app/Contents/MacOS/Lertivaint Explorer Helper",
    "bin/cef_subprocess_helper",
];

/// Chromium expects `<Renderer>.app` + matching `Helper (GPU).app` siblings under `Frameworks/`.
#[cfg(target_os = "macos")]
pub fn resolve_macos_cef_subprocess_helper(
    root: &Path,
    manifest: &MacosCefBundleManifest,
) -> Option<PathBuf> {
    for rel in MACOS_CEF_SUBPROCESS_FALLBACKS {
        let candidate = abs_under(root, rel);
        if candidate.is_file() {
            return Some(candidate);
        }
    }
    let primary = abs_under(root, &manifest.subprocess_helper_relative);
    if primary.is_file() {
        return Some(primary);
    }
    None
}

#[cfg(not(target_os = "macos"))]
#[allow(dead_code)] // non-mac stub for shared call sites; only used on macOS builds
pub fn resolve_macos_cef_subprocess_helper(
    _root: &std::path::Path,
    _manifest: &MacosCefBundleManifest,
) -> Option<PathBuf> {
    None
}

#[derive(Clone, Debug, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub struct MacosCefBundleStageDiag {
    pub manifest_present: bool,
    pub manifest_staged: bool,
    pub framework_embedded: bool,
    pub runtime_ready: bool,
}

/// Manifest + Framework varlığı — vitrin banner ve ayarlar paneli.
pub fn macos_cef_bundle_stage_diag() -> MacosCefBundleStageDiag {
    let manifest = load_macos_cef_bundle_manifest();
    let (manifest_present, manifest_staged, framework_embedded) = match manifest {
        Some(m) => (true, m.staged, m.cef_framework_embedded),
        None => (false, false, false),
    };
    MacosCefBundleStageDiag {
        manifest_present,
        manifest_staged,
        framework_embedded,
        runtime_ready: macos_cef_bundle_runtime_ready(),
    }
}

/// Kabuk iframe modu: `staged` ve bundle içinde gerçekten Framework var mı.
pub fn macos_cef_bundle_runtime_ready() -> bool {
    let Some(manifest) = load_macos_cef_bundle_manifest() else {
        return false;
    };
    if !manifest.staged {
        return false;
    }
    let root =
        resolve_macos_cef_bundle_root().unwrap_or_else(|| PathBuf::from(&manifest.bundle_root));
    #[cfg(target_os = "macos")]
    {
        let fw = abs_under(&root, &manifest.cef_framework_relative);
        if !fw.is_dir() {
            return false;
        }
        // Boş .framework klasörü vitrin placeholder'ında OSR'yi yanlışlıkla açmasın.
        let has_binary =
            fw.join("Chromium Embedded Framework").is_file() || fw.join("Versions").is_dir();
        if has_binary {
            return true;
        }
        // Intel CEF bazen yalnızca Versions/ + Libraries/ düzeni; embedded bundle rsync sonrası kabul et.
        manifest.cef_framework_embedded
            && std::fs::read_dir(&fw)
                .map(|mut d| d.next().is_some())
                .unwrap_or(false)
    }
    #[cfg(not(target_os = "macos"))]
    {
        let _ = root;
        manifest.staged
    }
}

#[cfg(target_os = "macos")]
fn abs_under(root: &Path, relative: &str) -> PathBuf {
    root.join(relative.trim_start_matches('/'))
}

#[cfg(target_os = "macos")]
fn app_bundle_from_macos_executable(exec: &Path) -> Option<PathBuf> {
    let macos = exec.parent()?;
    if macos.file_name()? != "MacOS" {
        return None;
    }
    let contents = macos.parent()?;
    let app = contents.parent()?;
    if app.extension()? != "app" {
        return None;
    }
    Some(app.to_path_buf())
}

/// `Lertivaint Explorer Renderer.app` for CEF `main_bundle_path` / ICU.
#[cfg(target_os = "macos")]
pub fn macos_cef_renderer_app_bundle_path(
    root: &Path,
    manifest: &MacosCefBundleManifest,
) -> Option<PathBuf> {
    if let Some(rel) = &manifest.explorer_renderer_bundle_relative {
        let exec = abs_under(root, rel);
        if let Some(app) = app_bundle_from_macos_executable(&exec) {
            if app.join("Contents/Resources/icudtl.dat").is_file() {
                return Some(app);
            }
        }
    }
    let default_app = root.join("Frameworks/Lertivaint Explorer Renderer.app");
    if default_app.join("Contents/Resources/icudtl.dat").is_file() {
        return Some(default_app);
    }
    None
}

/// Stage `bin/explorer-renderer` launcher — sets OSR/CEF env then exec Renderer.app Mach-O.
#[cfg(target_os = "macos")]
pub fn resolve_macos_bundled_renderer_launcher() -> Option<PathBuf> {
    let manifest = load_macos_cef_bundle_manifest()?;
    if !manifest.staged {
        return None;
    }
    let root = resolve_macos_cef_bundle_root()?;
    let launcher = root.join("bin/explorer-renderer");
    if launcher.is_file() {
        return Some(launcher);
    }
    None
}

/// CEF browser Mach-O (`.app/Contents/MacOS/...`), not the bash launcher.
#[cfg(target_os = "macos")]
pub fn resolve_macos_cef_renderer_executable() -> Option<PathBuf> {
    let manifest = load_macos_cef_bundle_manifest()?;
    if !manifest.staged {
        return None;
    }
    let root = resolve_macos_cef_bundle_root()?;
    if let Some(rel) = &manifest.explorer_renderer_bundle_relative {
        let exec = abs_under(&root, rel);
        if exec.is_file() {
            return Some(exec);
        }
    }
    let fallback = root.join(
        "Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer",
    );
    if fallback.is_file() {
        return Some(fallback);
    }
    None
}

/// Native shim expects `{root}/Resources/locales` (`lertiva_cef_osr_init2`).
#[cfg(target_os = "macos")]
fn staged_cef_init_root(stage_root: &Path) -> Option<String> {
    if stage_root.join("Resources").is_dir() {
        return Some(stage_root.to_string_lossy().into_owned());
    }
    let fw_parent = stage_root.join("Frameworks");
    if fw_parent.is_dir() {
        return Some(fw_parent.to_string_lossy().into_owned());
    }
    None
}

/// UD3.2 — paketlenmiş CEF yollarını ortam değişkenlerine yazar (yalnızca boşsa).
pub fn apply_macos_cef_bundle_env_if_unset() {
    #[cfg(not(target_os = "macos"))]
    {
        let _ = load_macos_cef_bundle_manifest();
    }
    #[cfg(target_os = "macos")]
    {
        let Some(manifest) = load_macos_cef_bundle_manifest() else {
            return;
        };
        if !manifest.staged {
            return;
        }
        let root =
            resolve_macos_cef_bundle_root().unwrap_or_else(|| PathBuf::from(&manifest.bundle_root));
        if std::env::var("LERTIVAINT_CEF_ROOT").is_err() {
            if let Some(cef_root) = staged_cef_init_root(&root) {
                std::env::set_var("LERTIVAINT_CEF_ROOT", cef_root);
            }
        }
        if std::env::var("LERTIVAINT_CEF_SUBPROCESS_PATH").is_err() {
            if let Some(helper) = resolve_macos_cef_subprocess_helper(&root, &manifest) {
                std::env::set_var(
                    "LERTIVAINT_CEF_SUBPROCESS_PATH",
                    helper.to_string_lossy().as_ref(),
                );
            }
        }
        if std::env::var("LERTIVAINT_CEF_SHIM_PATH").is_err() {
            if let Some(rel) = &manifest.shim_dylib_relative {
                let shim = abs_under(&root, rel);
                if shim.is_file() {
                    std::env::set_var("LERTIVAINT_CEF_SHIM_PATH", shim.to_string_lossy().as_ref());
                }
            }
        }
        if manifest.cef_framework_embedded {
            std::env::set_var("LERTIVAINT_CEF_EMBEDDED_IN_APP", "1");
            // Unsigned / ad-hoc .app beta: seatbelt init often blocks bundled dylib + CEF load.
            if std::env::var("LERTIVAINT_MACOS_SEATBELT_RENDERER").is_err() {
                std::env::set_var("LERTIVAINT_MACOS_SEATBELT_RENDERER", "0");
            }
        }
        if std::env::var("LERTIVAINT_RENDERER_BIN").is_err() {
            if let Some(exec) = resolve_macos_cef_renderer_executable() {
                std::env::set_var("LERTIVAINT_RENDERER_BIN", exec.to_string_lossy().as_ref());
            } else if let Some(rel) = &manifest.explorer_renderer_relative {
                let renderer = abs_under(&root, rel);
                if renderer.is_file() {
                    std::env::set_var(
                        "LERTIVAINT_RENDERER_BIN",
                        renderer.to_string_lossy().as_ref(),
                    );
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_diag_without_manifest_is_not_ready() {
        let d = macos_cef_bundle_stage_diag();
        if load_macos_cef_bundle_manifest().is_none() {
            assert!(!d.manifest_present);
            assert!(!d.runtime_ready);
        }
    }

    #[test]
    #[cfg(target_os = "macos")]
    fn renderer_app_bundle_parsed_from_exec_path() {
        let exec = PathBuf::from(
            "/stage/Frameworks/Lertivaint Explorer Renderer.app/Contents/MacOS/Lertivaint Explorer Renderer",
        );
        let app = super::app_bundle_from_macos_executable(&exec).expect("app bundle");
        assert!(app.ends_with("Lertivaint Explorer Renderer.app"));
    }

    #[test]
    fn ud32_manifest_contract_fields() {
        let sample = r#"{
            "schema": "lertivaint/macos-cef-bundle/1",
            "arch": "arm64",
            "staged": false,
            "bundle_root": "dist/macos-beta-cef-resources",
            "cef_framework_relative": "Frameworks/Chromium Embedded Framework.framework",
            "subprocess_helper_relative": "bin/cef_subprocess_helper",
            "cef_framework_embedded": true,
            "explorer_renderer_relative": "bin/explorer-renderer"
        }"#;
        let m: MacosCefBundleManifest = serde_json::from_str(sample).unwrap();
        assert_eq!(m.arch, "arm64");
        assert_eq!(m.schema, "lertivaint/macos-cef-bundle/1");
        assert!(m.cef_framework_embedded);
        assert_eq!(manifest_file_name(), "cef-bundle-manifest.json");
    }
}
