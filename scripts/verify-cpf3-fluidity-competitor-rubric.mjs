#!/usr/bin/env node
/** CPF-3R-4 — rakip akıcılık rubriği + baseline alanları. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const fixturePath = path.join(root, "testdata/osr/cpf3-fluidity-competitor-rubric-v1.json");
if (!fs.existsSync(fixturePath)) {
  errors.push("cpf3-fluidity-competitor-rubric-v1.json missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (fx.contract !== "cpf3-fluidity-competitor-rubric-v1") {
    errors.push("fixture: contract");
  }
  if (fx.chrome_reference_hz !== 60) errors.push("fixture: chrome_reference_hz");
  if (fx.intel_min_hz_contract_felt_percent !== 54) {
    errors.push("fixture: intel_min_hz_contract_felt_percent");
  }
  if (fx.arm64_58hz_compositor_felt_percent !== 86) {
    errors.push("fixture: arm64_58hz_compositor_felt_percent");
  }
  if (fx.rubric_scenario_count !== 3) errors.push("fixture: rubric_scenario_count");
  if (!Array.isArray(fx.scenarios) || fx.scenarios.length !== 3) {
    errors.push("fixture: scenarios length");
  }
  for (const id of ["light_static", "spa_scroll", "resize_dpr"]) {
    if (!fx.scenarios.some((s) => s.id === id)) errors.push(`fixture: scenario ${id}`);
  }
  for (const field of fx.required_fluidity_status_fields ?? []) {
    if (typeof field !== "string") errors.push("fixture: required_fluidity_status_fields");
  }
}

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("verify-cpf3-fluidity-100-r4.mjs")) {
  errors.push("CPF3_FLUIDITY_100.md: r4 verify");
}
if (!plan.includes("cpf3-fluidity-competitor-rubric-v1")) {
  errors.push("CPF3_FLUIDITY_100.md: rubric contract");
}

const perf = fs.readFileSync(path.join(root, "docs/PERFORMANCE_BUDGET.md"), "utf8");
if (!perf.includes("CPF-3R-4") && !perf.includes("competitor-rubric")) {
  errors.push("PERFORMANCE_BUDGET.md: CPF-3R-4 rubric section");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const rubricConst = 'CPF3_FLUIDITY_COMPETITOR_RUBRIC_CONTRACT: &str = "cpf3-fluidity-competitor-rubric-v1"';
if (!lib.includes(rubricConst)) {
  errors.push("lib.rs: CPF3_FLUIDITY_COMPETITOR_RUBRIC_CONTRACT");
}
for (const field of [
  "baseline_contract",
  "felt_fluidity_estimate_percent",
  "rubric_scenario_count",
  "chrome_reference_hz",
  "submit_to_present_budget_ms",
  "matrix_profile",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: OsrFluidityStatus.${field}`);
  }
}
if (!lib.includes("shell_osr_fluidity_baseline_snapshot")) {
  errors.push("lib.rs: shell_osr_fluidity_baseline_snapshot command");
}
if (!lib.includes("cpf3_felt_fluidity_estimate_percent")) {
  errors.push("lib.rs: cpf3_felt_fluidity_estimate_percent");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-competitor-rubric: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf3-fluidity-competitor-rubric: ok");