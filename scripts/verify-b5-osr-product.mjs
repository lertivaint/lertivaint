#!/usr/bin/env node
/**
 * B5 — OSR → GPU ürün kapısı (E5 + e2e_wired smoke + hardware matrix + perf budget).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/OSR_HARDWARE_MATRIX.md",
  "docs/OSR_PRODUCTION.md",
  "docs/PERFORMANCE_BUDGET.md",
  "scripts/run-osr-e2e-wired-smoke.sh",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b5-osr-product: missing ${p}`);
    process.exit(1);
  }
}

const matrix = readFileSync("docs/OSR_HARDWARE_MATRIX.md", "utf8");
for (const row of ["R1", "R2", "e2e_wired", "LERTIVAINT_OSR_E2E_REQUIRE_GPU"]) {
  if (!matrix.includes(row)) {
    console.error(`verify-b5-osr-product: OSR_HARDWARE_MATRIX missing ${row}`);
    process.exit(1);
  }
}

const perf = readFileSync("docs/PERFORMANCE_BUDGET.md", "utf8");
if (!perf.includes("OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS")) {
  console.error("verify-b5-osr-product: PERFORMANCE_BUDGET must list OSR frame budget");
  process.exit(1);
}

execSync("node scripts/check-perf-budget.mjs", { stdio: "inherit" });
execSync("node scripts/verify-e5-osr-production.mjs", { stdio: "inherit" });
execSync("bash scripts/run-osr-e2e-wired-smoke.sh", { stdio: "inherit" });
execSync("cargo test -p lertiva-core b5_ -q", { stdio: "inherit" });

console.log("verify-b5-osr-product: ok");
