#!/usr/bin/env node
/** CPF-3R-5 — Intel Hz his katmanları (kontrat 12 / mid 30 / aspirational 45). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const tierFx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf3-fluidity-intel-felt-tier-v1.json"), "utf8"),
);
if (tierFx.contract !== "cpf3-fluidity-intel-felt-tier-v1") {
  errors.push("fixture: intel felt tier contract");
}
if (tierFx.intel_felt_mid_hz !== 30 || tierFx.intel_felt_aspirational_hz !== 45) {
  errors.push("fixture: hz tiers");
}

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("verify-cpf3-fluidity-100-r5.mjs")) {
  errors.push("CPF3_FLUIDITY_100.md: r5 verify");
}
if (!plan.includes("shell-fluidity-diag")) {
  errors.push("CPF3_FLUIDITY_100.md: shell fluidity diag surface");
}
if (!plan.includes("cpf3-fluidity-chrome-premium-v1")) {
  errors.push("CPF3_FLUIDITY_100.md: chrome fluidity premium contract");
}

const perf = fs.readFileSync(path.join(root, "crates/lertiva-core/src/perf_budget.rs"), "utf8");
if (!perf.includes("OSR_FLUIDITY_INTEL_FELT_MID_HZ: f64 = 30.0")) {
  errors.push("perf_budget: mid hz");
}
if (!perf.includes("OSR_FLUIDITY_INTEL_FELT_ASPIRATIONAL_HZ: f64 = 45.0")) {
  errors.push("perf_budget: aspirational hz");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const needle of [
  'CPF3_FLUIDITY_INTEL_FELT_TIER_CONTRACT: &str = "cpf3-fluidity-intel-felt-tier-v1"',
  "intel_felt_tier",
  "intel_felt_mid_within_budget",
  "fn intel_felt_tier_label",
]) {
  if (!lib.includes(needle)) errors.push(`lib.rs: ${needle}`);
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-intel-felt-tier: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf3-fluidity-intel-felt-tier: ok");