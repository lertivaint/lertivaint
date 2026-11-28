#!/usr/bin/env node
/** P15 — multi-window OSR: viewport_window_label + emit_to + secondary CEF defer. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-multi-window-p15-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_MULTI_WINDOW_ROUTING_CONTRACT");
}
for (const needle of [
  "viewport_window_label",
  "emit_shell_navigate_rendered",
  "emit_to(window_label",
  "build_navigate_view_for_window",
  "renderer_sync_detached",
  "window_label: &str",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
if (!mainJs.includes("viewport_window_label")) {
  errors.push("main.js: viewport_window_label guard");
}
if (!mainJs.includes('"activate_tab"')) {
  errors.push("main.js: activate_tab window label invoke");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P15")) {
  errors.push("osr-three-layer-tab-sync.md: P15");
}

if (errors.length) {
  console.error("verify-mac-osr-multi-window-routing: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-multi-window-routing: ok (${contract})`);