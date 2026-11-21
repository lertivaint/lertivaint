#!/usr/bin/env node
/** CPF-3R-3 — arm64 compositor present Hz kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf3-fluidity-arm64-present-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf3-fluidity-arm64-present-v1") {
  errors.push("fixture: contract");
}
if (fixture.arm64_min_hz !== 55) {
  errors.push("fixture: arm64_min_hz");
}

const perf = fs.readFileSync(path.join(root, "crates/lertiva-core/src/perf_budget.rs"), "utf8");
if (!perf.includes("OSR_FLUIDITY_ARM64_MIN_HZ: f64 = 55.0")) {
  errors.push("perf_budget.rs: OSR_FLUIDITY_ARM64_MIN_HZ");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const needles = [
  "CPF3_FLUIDITY_ARM64_PRESENT_CONTRACT",
  "record_osr_compositor_present_sample",
  "osr_compositor_present_hz_estimate",
  "compositor_present_hz_estimate",
  "arm64_present_hz_within_budget",
  "shell_osr_compositor_present_tick",
];
for (const n of needles) {
  if (!lib.includes(n)) {
    errors.push(`lib.rs: ${n}`);
  }
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("shell_osr_compositor_present_tick")) {
  errors.push("main.js: shell_osr_compositor_present_tick");
}
if (!mainJs.includes("paintCompositorPresentTick")) {
  errors.push("main.js: paintCompositorPresentTick");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-arm64-present: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf3-fluidity-arm64-present: ok");