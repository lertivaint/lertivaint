#!/usr/bin/env node
/** P16 — post-input CEF paint commit + lag telemetry. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-input-cef-lag-p16-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const needle of [
  `MAC_OSR_INPUT_CEF_LAG_CONTRACT: &str = "${contract}"`,
  "post_input_paint_committed",
  "cef_document_paint_lag_ms",
  "osr_input_apply_post_paint",
  "input_cef_paint_lag",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
if (!mainJs.includes("ack?.render")) {
  errors.push("main.js: osr_input ack render fast path");
}

const signoff = fs.readFileSync(
  path.join(root, "scripts/verify-mac-osr-tab-sync-signoff.mjs"),
  "utf8",
);
if (!signoff.includes("input_cef_paint_lag")) {
  errors.push("tab-sync-signoff: input_cef_paint_lag rubric");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P16")) {
  errors.push("osr-three-layer-tab-sync.md: P16");
}

if (errors.length) {
  console.error("verify-mac-osr-input-cef-lag: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-input-cef-lag: ok (${contract})`);