#!/usr/bin/env node
/** CPF-3R-6 — arm64 compositor Chrome 60 Hz hedefi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/osr/cpf3-fluidity-arm64-chrome-60-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== "cpf3-fluidity-arm64-chrome-60-v1") {
  errors.push("fixture: contract");
}
if (fixture.arm64_chrome_target_hz !== 60) {
  errors.push("fixture: arm64_chrome_target_hz");
}

const perf = fs.readFileSync(path.join(root, "crates/lertiva-core/src/perf_budget.rs"), "utf8");
if (!perf.includes("OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ: f64 = 60.0")) {
  errors.push("perf_budget.rs: OSR_FLUIDITY_ARM64_CHROME_TARGET_HZ");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const n of [
  "CPF3_FLUIDITY_ARM64_CHROME_CONTRACT",
  "arm64_chrome_target_hz",
  "arm64_chrome_hz_within_budget",
  "cpf3_arm64_compositor_chrome_60_hz_budget_met",
]) {
  if (!lib.includes(n)) {
    errors.push(`lib.rs: ${n}`);
  }
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-arm64-chrome-60: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf3-fluidity-arm64-chrome-60: ok");