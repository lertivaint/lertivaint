#!/usr/bin/env node
/** P14 — explorer-osr-tab-sync committed_tab_id from renderer commit, not active alias. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-committed-tab-p14-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_COMMITTED_TAB_TELEMETRY_CONTRACT: &str =\n    "${contract}"`)) {
  if (!lib.includes(`"${contract}"`)) {
    errors.push("lib.rs: MAC_OSR_COMMITTED_TAB_TELEMETRY_CONTRACT");
  }
}
for (const needle of [
  "OSR_RENDERER_COMMITTED_TAB_ID",
  "record_osr_renderer_committed_tab",
  "shell_apply_renderer_navigation_meta",
  "osr_renderer_committed_tab_id_or_active",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}
if (
  !lib.includes("persist_explorer_osr_tab_sync_snapshot(active, committed") &&
  !lib.includes("persist_explorer_osr_tab_sync_snapshot(\n        active,\n        committed")
) {
  errors.push("lib.rs: shell_osr_runtime_tab_sync must persist active vs committed");
}
if (
  !lib.includes("if shell.active_tab_id == tab_id") &&
  !lib.includes("shell.active_tab_id == tab_id")
) {
  errors.push("lib.rs: osr_input paint_tick guard");
}
if (!lib.includes("osr_renderer_committed_tab_id: committed")) {
  errors.push("lib.rs: ShellRuntimeDiagView committed telemetry");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P14")) {
  errors.push("osr-three-layer-tab-sync.md: P14");
}

if (errors.length) {
  console.error("verify-mac-osr-committed-tab-telemetry: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-committed-tab-telemetry: ok (${contract})`);