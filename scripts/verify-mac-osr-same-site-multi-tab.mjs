#!/usr/bin/env node
/** P11 — aynı origin çok sekme: site_cef_live_tab + PaintTickNeedsNavigate. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-same-site-tab-p11-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_SAME_SITE_MULTI_TAB_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_SAME_SITE_MULTI_TAB_CONTRACT");
}
if (!lib.includes("PaintTickNeedsNavigate")) {
  errors.push("lib.rs: paint_tick resync navigate fallback");
}
if (!lib.includes("cef_displays_tab")) {
  errors.push("lib.rs: cef_displays_tab in active_tab_wants_cef_navigate");
}

const hostRs = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/host.rs"),
  "utf8",
);
for (const needle of [
  "site_cef_live_tab",
  "PaintTickNeedsNavigate",
  "cef_displays_tab",
  "same_site_paint_tick_needs_navigate",
]) {
  if (!hostRs.includes(needle)) {
    errors.push(`host.rs: missing ${needle}`);
  }
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P11")) {
  errors.push("osr-three-layer-tab-sync.md: P11 section");
}

if (errors.length) {
  console.error("verify-mac-osr-same-site-multi-tab: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-same-site-multi-tab: ok (${contract})`);