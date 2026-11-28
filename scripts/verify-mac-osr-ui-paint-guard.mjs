#!/usr/bin/env node
/** P13 — main.js stale OSR paint guard (preview + live RAF). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-ui-paint-guard-p13-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_UI_PAINT_GUARD_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_UI_PAINT_GUARD_CONTRACT");
}

const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
for (const needle of [
  "function renderMatchesActiveShellTab",
  "function shellActiveTabId",
  "paintOsrFromRender: stale render",
  "presentOsrLiveFrameFromCachedShmFast",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}
if (!mainJs.includes("renderMatchesActiveShellTab(r)")) {
  errors.push("main.js: paintOsrFromRender must call renderMatchesActiveShellTab");
}
const fastIdx = mainJs.indexOf("function presentOsrLiveFrameFromCachedShmFast");
const fastBody = mainJs.slice(fastIdx, fastIdx + 900);
if (!fastBody.includes("renderMatchesActiveShellTab(r)")) {
  errors.push("main.js: presentOsrLiveFrameFromCachedShmFast guard");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P13")) {
  errors.push("osr-three-layer-tab-sync.md: P13");
}

if (errors.length) {
  console.error("verify-mac-osr-ui-paint-guard: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-ui-paint-guard: ok (${contract})`);