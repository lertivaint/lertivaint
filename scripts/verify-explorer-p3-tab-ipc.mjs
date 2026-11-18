#!/usr/bin/env node
/** P3.2 — multi-tab IPC: probe command + launch-trace env. */
import { readFileSync } from "node:fs";

const lib = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const shellLib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const trace = readFileSync("scripts/mac-explorer-launch-trace.sh", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");

if (!shellLib.includes("PRODUCT_NEWTAB_HOME")) {
  console.error("verify-explorer-p3-tab-ipc: lertiva_shell must export PRODUCT_NEWTAB_HOME");
  process.exit(1);
}
if (!lib.includes("run_startup_tab_probe_if_traced") || !lib.includes("explorer-tab-probe")) {
  console.error("verify-explorer-p3-tab-ipc: startup tab probe trace missing");
  process.exit(1);
}
if (!lib.includes("shell_tab_probe_new") || !lib.includes("LERTIVAINT_SHELL_TAB_PROBE")) {
  console.error("verify-explorer-p3-tab-ipc: shell_tab_probe_new missing");
  process.exit(1);
}
if (!lib.includes("0.0.33-p3-tab-ipc")) {
  console.error("verify-explorer-p3-tab-ipc: wave must be 0.0.33-p3-tab-ipc");
  process.exit(1);
}
if (!lib.includes("tab_probe_env")) {
  console.error("verify-explorer-p3-tab-ipc: shell_runtime_diag.tab_probe_env missing");
  process.exit(1);
}
if (!trace.includes("LERTIVAINT_SHELL_TAB_PROBE=1")) {
  console.error("verify-explorer-p3-tab-ipc: launch-trace must export tab probe env");
  process.exit(1);
}
if (!mainJs.includes("shellActionNewTab") || !mainJs.includes("shellActionsReady")) {
  console.error("verify-explorer-p3-tab-ipc: shell new_tab UI wiring missing");
  process.exit(1);
}
console.log("verify-explorer-p3-tab-ipc: ok");