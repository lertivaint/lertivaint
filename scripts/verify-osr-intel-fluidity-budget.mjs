#!/usr/bin/env node
/** Intel CPU-OSR akıcılık bütçesi — CPF-3R-0 ile hizalı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const perf = fs.readFileSync(path.join(root, "docs/PERFORMANCE_BUDGET.md"), "utf8");
if (!perf.includes("OSR_FLUIDITY_INTEL_MIN_HZ") || !perf.includes("12 Hz")) {
  errors.push("PERFORMANCE_BUDGET.md: Intel min Hz");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const perfRs = fs.readFileSync(path.join(root, "crates/lertiva-core/src/perf_budget.rs"), "utf8");
if (!perfRs.includes("OSR_FLUIDITY_INTEL_MIN_HZ: f64 = 12.0")) {
  errors.push("perf_budget: OSR_FLUIDITY_INTEL_MIN_HZ");
}
if (!lib.includes("lertiva_core::perf_budget::OSR_FLUIDITY_INTEL_MIN_HZ")) {
  errors.push("lib.rs: OSR_FLUIDITY_INTEL_MIN_HZ from perf_budget");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf3-fluidity-hz-jank-fixture.json"), "utf8"),
);
if (fx.intel_min_hz !== 12) {
  errors.push("fixture: intel_min_hz");
}

if (!fs.existsSync(path.join(root, "scripts/verify-cpf3-fluidity-100-r0.mjs"))) {
  errors.push("verify-cpf3-fluidity-100-r0.mjs missing");
}

if (errors.length) {
  console.error("verify-osr-intel-fluidity-budget: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf3-fluidity-budget.mjs", { cwd: root, stdio: "pipe" });
console.log("verify-osr-intel-fluidity-budget: ok");