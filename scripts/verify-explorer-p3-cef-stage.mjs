#!/usr/bin/env node
/** P3 — CEF stage diag IPC + bootstrap uses backend navigate view (not forced iframe). */
import { readFileSync } from "node:fs";

const lib = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
const bridge = readFileSync("crates/lertiva-bridge/src/macos_cef_bundle.rs", "utf8");

if (!lib.includes("cef_runtime_ready") || !lib.includes("shell_promote_cef_osr")) {
  console.error("verify-explorer-p3-cef-stage: Rust P3 IPC missing");
  process.exit(1);
}
if (!lib.includes("cef_runtime_ready") || !lib.includes("macos_cef_bundle_stage_diag")) {
  console.error("verify-explorer-p3-cef-stage: CEF stage IPC regressed");
  process.exit(1);
}
if (!bridge.includes("macos_cef_bundle_stage_diag")) {
  console.error("verify-explorer-p3-cef-stage: macos_cef_bundle_stage_diag missing");
  process.exit(1);
}
if (!mainJs.includes("shell_current_navigate_view")) {
  console.error("verify-explorer-p3-cef-stage: bootstrap must use shell_current_navigate_view");
  process.exit(1);
}
if (!mainJs.includes("cef_runtime_ready") || !mainJs.includes("__lertivaRefreshEngineGate")) {
  console.error("verify-explorer-p3-cef-stage: engine gate refresh / cef_runtime_ready missing");
  process.exit(1);
}
console.log("verify-explorer-p3-cef-stage: ok");