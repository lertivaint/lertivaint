#!/usr/bin/env node
/** CPF-2 — set_view / viewport coalesce kapıları. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const osrView = fs.readFileSync(
  path.join(root, "crates/lertiva-renderer/src/osr_view.rs"),
  "utf8",
);
if (!osrView.includes("LAST_CEF_APPLY")) {
  errors.push("osr_view.rs: LAST_CEF_APPLY coalesce missing");
}
if (!osrView.includes("remember_osr_view_coalesces_identical")) {
  errors.push("osr_view.rs: coalesce test missing");
}

const shim = fs.readFileSync(
  path.join(root, "crates/lertiva-cef-shim/src/lib.rs"),
  "utf8",
);
if (!shim.includes("static LAST: Mutex<Option<(i32, i32, f32)>>")) {
  errors.push("cef-shim: set_osr_view coalesce missing");
}

const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
for (const needle of [
  "OSR_VIEWPORT_QUANTUM",
  "quantizeOsrDim",
  "OSR_VIEWPORT_SYNC_MS",
  "enableOsrViewportPeriodicSync",
  "cpf2-osr-boot-viewport-defer-v1",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

const host = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/host.rs"),
  "utf8",
);
if (!host.includes("if self.osr_viewport == next")) {
  errors.push("host.rs: set_osr_viewport idempotent check missing");
}

if (errors.length) {
  console.error("verify-cpf2-osr-view-coalesce: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf2-osr-view-coalesce: ok");