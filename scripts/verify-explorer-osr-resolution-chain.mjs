#!/usr/bin/env node
/** OSR üretim zinciri: view env ↔ SHM bütçe ↔ shell canvas layout. */
import { readFileSync } from "node:fs";

const errors = [];

function mustInclude(path, needle, label) {
  const text = readFileSync(path, "utf8");
  if (!text.includes(needle)) {
    errors.push(`${path}: missing ${label}`);
  }
}

function mustNotInclude(path, needle, label) {
  const text = readFileSync(path, "utf8");
  if (text.includes(needle)) {
    errors.push(`${path}: forbidden ${label}`);
  }
}

mustInclude(
  "crates/lertiva-core/src/osr_shm.rs",
  "product_shm_byte_budget",
  "SHM budget helper",
);
mustInclude(
  "crates/lertiva-bridge/src/renderer_env.rs",
  "LERTIVAINT_OSR_SHM_MAX_BYTES",
  "renderer SHM max env",
);
mustInclude("apps/explorer-desktop/ui/main.js", "displayWidth", "layout uses display pixels");
mustInclude("apps/explorer-desktop/ui/main.js", "syncOsrViewportToShell", "live viewport IPC");
mustInclude("apps/explorer-desktop/ui/main.js", "shell_set_osr_viewport", "tauri viewport command");
mustInclude("crates/lertiva-core/src/lib.rs", "view_width_dip", "navigate viewport IPC");
mustInclude("native/cef_osr_shim/lertiva_cef_osr.h", "lertiva_cef_osr_set_view", "CEF resize export");
mustInclude("crates/lertiva-core/src/osr_shm.rs", "display_read_max", "no extra SHM downscale");
mustInclude("apps/explorer-desktop/ui/main.js", "fitOsrCanvasCssSize", "canvas DIP 1:1 mapping");
mustInclude("apps/explorer-desktop/ui/main.js", "shell_osr_device_scale", "tauri window scale_factor");
mustInclude("apps/explorer-desktop/ui/main.js", "watchOsrDprChanges", "DPR change listener");
mustInclude(
  "crates/lertiva-bridge/src/host.rs",
  "effective_osr_device_scale",
  "IPC default DPR",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "smoke_contract",
  "Mac CEF helper smoke entry",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  'bundled-smoke-chain-nav-from-out.mjs" shrink',
  "bash 3.2 shrink via mjs stdin (no inline node -e)",
);
mustNotInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "<<'NODE'",
  "duplicate NODE heredoc tag (macOS bash 3.2)",
);
mustNotInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "node <<'",
  "heredoc inside bash (macOS bash 3.2 $() parse)",
);
mustNotInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "node --input-type=module -e",
  "inline module -e (bash $(chunk) / quoting)",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "mac-explorer-bundled-renderer-smoke-mock.mjs",
  "mock IPC via external mjs (bash 3.2)",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "mac-explorer-bundled-renderer-smoke-cef.mjs",
  "CEF IPC via external mjs (bash 3.2)",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke-cef.mjs",
  'type: "paint_tick"',
  "bundled smoke paint_tick IPC",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "v48-shm-best-nav-line",
  "smoke v47 assert log field",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "bundled_smoke_shm_path",
  "smoke shm path from log",
);
mustInclude(
  "scripts/bundled-smoke-chain-nav-from-out.mjs",
  'mode === "field"',
  "smoke field CLI",
);
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "bootstrapShellSessionWithTimeout",
  "shell bootstrap timeout",
);
mustInclude(
  "apps/explorer-desktop/ui/chrome-omnibox-boot.js",
  "omniboxBootReady",
  "early omnibox navigate boot",
);
mustInclude(
  "apps/explorer-desktop/ui/index.html",
  'value=""',
  "omnibox without static newtab default",
);
mustInclude(
  "scripts/bundled-smoke-chain-nav-from-out.mjs",
  "bestNavLineMetrics",
  "bundled smoke chain nav helper",
);
mustInclude(
  "scripts/bundled-smoke-chain-nav-from-out.mjs",
  "ntpCefSkippedNavOk",
  "NTP cef-skipped bundled pass",
);
mustInclude(
  "scripts/test-bundled-smoke-chain-nav.mjs",
  "oldFirstMatchTrap",
  "chain nav regression fixture",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ASSERT_FULL_SHM",
  "optional full SHM smoke assert",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ACCEPT_LIVE_HELPERS",
  "smoke live Explorer helper pool",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_BUNDLED_SMOKE_CHAIN_NAV_OK",
  "bundled smoke chain_nav paint fallback",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "chain_nav=",
  "bundled smoke chain_nav meta",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "|| LIVE_HELPER_COUNT=0",
  "macOS pgrep no-match guard",
);
mustInclude("apps/explorer-desktop/ui/main.js", "osrMustUseFullShmDisplay", "CEF blocks 160px IPC stretch");
mustInclude("apps/explorer-desktop/ui/main.js", "OSR_VIEWPORT_QUANTUM", "CPF-2 viewport coalesce");
mustInclude("apps/explorer-desktop/ui/main.js", "osrPreviewTooBlockyForFrame", "blocks tiny preview fallback");
mustInclude("apps/explorer-desktop/ui/main.js", "invokeOsrPaintTick", "DPR before paint tick");
{
  const libRs = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
  const wave =
    libRs.match(/EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*\n\s*"([^"]+)"/s)?.[1] ??
    libRs.match(/EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*"([^"]+)"/)?.[1];
  if (!wave) {
    errors.push("apps/explorer-desktop/src-tauri/src/lib.rs: missing shell wave");
  }
}
mustInclude("apps/explorer-desktop/ui/main.js", "hudPaintPath", "no duplicate paintPath const");
mustInclude(
  "scripts/lint.mjs",
  "verify-explorer-main-js-syntax.mjs",
  "main.js syntax gate",
);
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  'dataset.shellBootComplete = "1"',
  "shell boot complete after bootstrap",
);
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "shellMainModuleActive",
  "main module active gate",
);
mustInclude(
  "apps/explorer-desktop/ui/shell-actions-registry.js",
  "shellEarlyNewTab",
  "early new_tab before main.js",
);
mustInclude("apps/explorer-desktop/ui/index.html", "45000", "shell boot watchdog");
mustInclude("apps/explorer-desktop/ui/main.js", "bootGuiOsrSmokePump", "gui smoke boot pump");
mustInclude(
  "scripts/run-explorer-osr-parity-contract.sh",
  "verify-explorer-osr-resolution-chain.mjs",
  "parity contract runner",
);
mustInclude(
  ".github/workflows/check.yml",
  "explorer-osr-parity-contract",
  "check parity job",
);
mustInclude(
  ".github/workflows/mac-osr-parity-matrix.yml",
  "mac-osr-parity-matrix",
  "mac parity workflow",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "LERTIVAINT_SMOKE_ASSERT_SURFACE_VISIBLE",
  "surface visible smoke gate",
);
mustInclude(
  "scripts/mac-explorer-osr-parity-matrix.sh",
  "mac-explorer-osr-parity-matrix",
  "osr parity matrix",
);
mustInclude(
  "scripts/mac-vitrin-publish-and-osr-smoke.sh",
  "mac-explorer-osr-parity-matrix",
  "publish parity matrix",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "LERTIVAINT_EXPLORER_OSR_GUI_SMOKE",
  "gui osr smoke env",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ASSERT_LVOS_CHAIN",
  "lvos chain assert",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ASSERT_OSR_DPR",
  "dpr viewport smoke assert",
);
mustInclude(
  "crates/lertiva-core/src/osr_shm.rs",
  "paint_pixel_dims",
  "viewport pixel grid",
);
mustInclude("crates/lertiva-renderer/src/osr_view.rs", "last_osr_view", "viewport echo");
mustInclude("apps/explorer-desktop/ui/main.js", "osrShmReadCaps", "full-res shm read during nav");
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ASSERT_NON_BLANK_FRAME",
  "non-blank frame assert",
);
mustInclude(
  "scripts/bundled-smoke-chain-nav-from-out.mjs",
  "chainMatchOkFromSmokeText",
  "chain match helper",
);
mustInclude(
  "scripts/mac-explorer-app-gui-osr-smoke.sh",
  "mac-explorer-app-gui-osr-smoke",
  "gui osr smoke script",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "shell_osr_resolution_chain_probe",
  "resolution chain IPC",
);
mustInclude("apps/explorer-desktop/ui/main.js", "confirmCompositorSurfaceVisible", "surface visible");
mustInclude("apps/explorer-desktop/ui/main.js", "maybeResolutionChainProbe", "chain probe UI");
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ASSERT_CHAIN_MATCH",
  "chain match smoke",
);
mustInclude(
  "scripts/mac-vitrin-publish-and-osr-smoke.sh",
  "mac-vitrin-publish-and-osr-smoke",
  "publish and osr smoke",
);
mustInclude("apps/explorer-desktop/ui/main.js", "layoutCompositorViewportChain", "viewport-aligned compositor");
mustInclude("apps/explorer-desktop/ui/main.js", "compositorVisibleFallbackIfNeeded", "compositor visible fallback");
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "shell_osr_shm_blank_check",
  "shm blank check IPC",
);
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_ASSERT_PAINT_TICK",
  "paint tick smoke assert",
);
mustInclude(
  "scripts/mac-explorer-app-osr-e2e-smoke.sh",
  "mac-explorer-app-osr-e2e-smoke",
  "app osr e2e smoke",
);
mustInclude("apps/explorer-desktop/ui/main.js", "osrCompositorSkipCanvas", "compositor skip gate");
mustInclude("apps/explorer-desktop/ui/main.js", "paintCompositorPresentTick", "compositor present tick");
mustInclude("apps/explorer-desktop/ui/main.js", "osrCompositorSession", "compositor live-only session");
mustInclude("apps/explorer-desktop/ui/main.js", "compositorPrimeIntervalMs", "hw/window 60hz prime");
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "syncCompositorViewportForPresent",
  "compositor viewport sync",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "shell_osr_compositor_gate",
  "compositor gate IPC",
);
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "shell_osr_compositor_gate",
  "compositor gate invoke",
);
mustInclude("apps/explorer-desktop/ui/styles.css", "osr-canvas--bypass-present", "bypass present canvas");
mustInclude(
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
  "LERTIVAINT_SMOKE_COMPOSITOR_CAPABLE",
  "smoke compositor capable preset",
);
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "shell_osr_compositor_present_tick",
  "memfd compositor tick IPC",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "shell_osr_compositor_present_tick",
  "memfd compositor command",
);
mustInclude(
  "crates/lertiva-osr-gpu/src/macos_product.rs",
  "osr_product_path_from_paint_path",
  "paint to product path",
);
mustInclude("apps/explorer-desktop/ui/styles.css", "osr-canvas--compositor-present", "hw present hidden canvas");
mustInclude(
  "crates/lertiva-osr-gpu/src/macos_product.rs",
  "tauri-hw-present",
  "hw present paint path",
);
mustInclude("apps/explorer-desktop/ui/main.js", "layoutOsrCompositorWithoutBlit", "skip canvas blit");
mustInclude("apps/explorer-desktop/ui/styles.css", "osr-canvas--compositor-live", "compositor canvas chrome");
mustInclude(
  "crates/lertiva-osr-gpu/src/macos_product.rs",
  "osr_paint_path_from_texture_stage",
  "live surface paint path",
);
mustInclude(
  "crates/lertiva-core/src/osr_macos.rs",
  "LERTIVAINT_TAURI_WGPU_SURFACE_LIVE",
  "aarch64 live surface env",
);
mustInclude("apps/explorer-desktop/ui/main.js", "createImageBitmap", "full-frame bitmap blit");
mustInclude("apps/explorer-desktop/ui/main.js", "primeMacosMetalOsrFromShm", "metal texture prime");
mustInclude("apps/explorer-desktop/ui/main.js", "desynchronized", "low-latency canvas");
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "shell_osr_external_texture_prime",
  "tauri external prime IPC",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "shell_osr_external_texture_prime",
  "tauri external prime command",
);
mustInclude(
  "crates/lertiva-osr-gpu/src/macos_product.rs",
  "osr_paint_path_from_metal_stage",
  "paint path helper",
);
mustInclude("apps/explorer-desktop/ui/main.js", "OSR_LIVE_IDLE_MS", "live loop idle cadence");
mustInclude("apps/explorer-desktop/ui/main.js", "scheduleOsrPaintAfterInput", "wheel paint coalesce");
mustInclude("apps/explorer-desktop/ui/main.js", "startOsrRefreshPaintBurst", "refresh paint burst");
mustInclude("apps/explorer-desktop/ui/main.js", "updateOsrChainHud", "OSR chain dev HUD");
mustInclude("apps/explorer-desktop/ui/index.html", "osr-chain-hud", "OSR chain HUD element");
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "cpf3-osr-black-frame-pump-v1",
  "reject black LVOS + sustained paint_tick pump",
);
mustInclude("apps/explorer-desktop/ui/main.js", "isOsrShmMostlyBlank", "blank LVOS gate before canvas blit");
mustInclude("apps/explorer-desktop/ui/main.js", "OSR_BLANK_FRAME_MAX_RATIO", "blank ratio threshold");
mustInclude(
  "apps/explorer-desktop/ui/main.js",
  "navigateViewDisplayReady",
  "blank-aware navigate poll",
);
mustInclude(
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "Deferred navigate clears meta",
  "paint_tick without shell meta",
);

if (!readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8").includes("1536")) {
  errors.push("renderer_env: default OSR view width 1536");
}

if (errors.length) {
  console.error("verify-explorer-osr-resolution-chain: FAIL");
  for (const e of errors) console.error(" -", e);
  process.exit(1);
}
console.log("verify-explorer-osr-resolution-chain: ok");