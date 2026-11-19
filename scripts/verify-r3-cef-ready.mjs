#!/usr/bin/env node
/**
 * R3 repo kapısı — scriptler ve dmg gömme; canlı CEF yalnızca Mac'te.
 */
import { existsSync, readFileSync } from "node:fs";

const must = [
  "scripts/write-cef-bundle-manifest.mjs",
  "scripts/resolve-cef-macos-download.mjs",
  "scripts/verify-cef-capi-headers.mjs",
  "native/cef_osr_shim/lertiva_cef_capi.h",
  "scripts/download-cef-macos.sh",
  "scripts/mac-r3-cef-pipeline.sh",
  "scripts/mac-r3-deps-check.sh",
  "scripts/mac-vitrin-publish-cef-auto.sh",
  "scripts/mac-explorer-cef-navigate-diagnose.sh",
  "scripts/run-explorer-r3-gate.sh",
  "docs/MAC_R3_CEF_INTEL.md",
];
const errors = [];
for (const p of must) {
  if (!existsSync(p)) errors.push(`missing ${p}`);
}
const stage = readFileSync("scripts/stage-macos-cef-for-bundle.sh", "utf8");
if (!stage.includes("write-cef-bundle-manifest.mjs")) {
  errors.push("stage-macos-cef-for-bundle must use write-cef-bundle-manifest.mjs");
}
if (!stage.includes("icudtl.dat")) {
  errors.push("stage-macos-cef-for-bundle must verify icudtl.dat");
}
const dmg = readFileSync("scripts/package-macos-unsigned-dmg.sh", "utf8");
if (!dmg.includes("Contents/Resources/macos-beta-cef-resources")) {
  errors.push("package-macos-unsigned-dmg must embed CEF resources");
}
const boot = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");
if (!boot.includes("LERTIVAINT_SHELL_IFRAME_FALLBACK") || !boot.includes('"0"')) {
  errors.push("bootstrap must disable iframe default when CEF staged");
}
const pipeline = readFileSync("scripts/mac-r3-cef-pipeline.sh", "utf8");
if (!pipeline.includes("verify-r3-cef-ready.mjs")) {
  errors.push("mac-r3-cef-pipeline must run verify-r3-cef-ready.mjs");
}
const download = readFileSync("scripts/download-cef-macos.sh", "utf8");
if (!download.includes("resolve-cef-macos-download.mjs")) {
  errors.push("download-cef-macos must resolve pin via Spotify index.json");
}
const pin132 = "132.3.2+g4997b2f+chromium-132.0.6834.161";
if (!pipeline.includes(pin132)) {
  errors.push("mac-r3-cef-pipeline default CEF pin must match CEF_BINARY_MATRIX");
}
const tauri = readFileSync("apps/explorer-desktop/src-tauri/tauri.conf.json", "utf8");
if (
  !tauri.includes("macos-beta-cef-resources") ||
  !tauri.includes("cef-bundle-manifest.json")
) {
  errors.push(
    "tauri.conf.json must embed cef-bundle-manifest (full CEF via package-macos rsync)"
  );
}
const cefAuto = readFileSync("scripts/mac-vitrin-publish-cef-auto.sh", "utf8");
if (!cefAuto.includes("mac-r3-cef-pipeline.sh")) {
  errors.push("mac-vitrin-publish-cef-auto must exec mac-r3-cef-pipeline.sh");
}
const macLoad = readFileSync("native/cef_osr_shim/lertiva_cef_osr_mac_load.mm", "utf8");
const cmakeShim = readFileSync("native/cef_osr_shim/CMakeLists.txt", "utf8");
if (!macLoad.includes("cef_load_library") || !cmakeShim.includes("libcef_dll_wrapper.a")) {
  errors.push("macOS shim must link libcef_dll_wrapper.a and call cef_load_library");
}
if (!macLoad.includes("dlsym") || !macLoad.includes("LERTIVA_CEF_API_VERSION")) {
  errors.push("mac_load must report API hash via dlsym after CEF load");
}
const hostRs = readFileSync("crates/lertiva-bridge/src/host.rs", "utf8");
if (!hostRs.includes("resolve_macos_cef_renderer_executable")) {
  errors.push("RendererHost must spawn macOS CEF Renderer.app Mach-O directly");
}
const rendererEnv = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");
if (!rendererEnv.includes("LERTIVAINT_CEF_MAIN_BUNDLE_PATH")) {
  errors.push("renderer_env must set LERTIVAINT_CEF_MAIN_BUNDLE_PATH for embedded CEF child");
}
const bundledLaunch = readFileSync("scripts/explorer-renderer-bundled-launch.sh", "utf8");
if (!bundledLaunch.includes("cef-bundle-manifest.json")) {
  errors.push("explorer-renderer-bundled-launch must read subprocess path from cef-bundle-manifest.json");
}
if (!bundledLaunch.includes("LERTIVAINT_CEF_MAIN_BUNDLE_PATH")) {
  errors.push("bundled renderer launcher must set LERTIVAINT_CEF_MAIN_BUNDLE_PATH to Renderer.app");
}
if (bundledLaunch.includes("Lertivaint Explorer.app")) {
  errors.push("bundled renderer launcher must not set main bundle to Explorer.app");
}
const bundledIpc = readFileSync("scripts/mac-explorer-renderer-bundled-ipc.sh", "utf8");
if (!bundledIpc.includes("cef-bundle-manifest.json")) {
  errors.push("mac-explorer-renderer-bundled-ipc must read subprocess path from manifest");
}
const helperStage = readFileSync("scripts/stage-macos-cef-helper-app.sh", "utf8");
if (!helperStage.includes("icudtl.dat")) {
  errors.push("stage-macos-cef-helper-app must copy Resources into Helper.app");
}
const rendererAppStage = readFileSync("scripts/stage-macos-cef-renderer-app.sh", "utf8");
if (!rendererAppStage.includes("icudtl.dat")) {
  errors.push("stage-macos-cef-renderer-app must copy Resources into Renderer.app");
}
const stageBundle = readFileSync("scripts/stage-macos-cef-for-bundle.sh", "utf8");
if (!stageBundle.includes("stage-macos-cef-renderer-app.sh")) {
  errors.push("stage-macos-cef-for-bundle must stage Renderer.app");
}
if (!bundledLaunch.includes("Lertivaint Explorer Renderer.app")) {
  errors.push("explorer-renderer-bundled-launch must exec Renderer.app binary");
}
if (!macLoad.includes("NSBundle") || !macLoad.includes("bundleWithPath")) {
  errors.push("mac_load must register CEF.framework via NSBundle before dlopen");
}
if (!macLoad.includes("executablePath") || !macLoad.includes("RTLD_FIRST")) {
  errors.push("mac_load must dlopen CEF via NSBundle executablePath (ICU bundle)");
}
const rendererAppStage2 = readFileSync("scripts/stage-macos-cef-renderer-app.sh", "utf8");
if (!rendererAppStage2.includes("Contents/Frameworks/Chromium Embedded Framework.framework")) {
  errors.push("stage-macos-cef-renderer-app must symlink CEF.framework inside Renderer.app");
}

if (errors.length) {
  console.error("verify-r3-cef-ready: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-r3-cef-ready: ok (Mac: ./scripts/mac-r3-cef-pipeline.sh)");