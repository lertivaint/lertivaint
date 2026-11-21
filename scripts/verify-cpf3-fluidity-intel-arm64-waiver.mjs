#!/usr/bin/env node
/** CPF-3R-6 — Intel x86_64 arm64 compositor Hz saha waiver. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/osr/cpf3-fluidity-intel-field-r5-signoff-v1.json"),
    "utf8",
  ),
);
const ref = fixture.reference_snapshot;
const gates = fixture.field_date && fixture.shell_osr_fluidity_status_gates;
if (!gates) {
  errors.push("fixture: gates");
}
if (fixture.waiver_for !== "cpf3-fluidity-intel-arm64-field-waiver-v1") {
  errors.push("fixture: waiver_for");
}
if (ref.hz_estimate < gates.hz_estimate_min) {
  errors.push("fixture: reference hz below gate");
}
if (!gates.intel_felt_tier_accept.includes(ref.intel_felt_tier)) {
  errors.push("fixture: reference intel_felt_tier");
}
if (ref.felt_fluidity_estimate_percent < gates.felt_fluidity_estimate_percent_min) {
  errors.push("fixture: reference felt percent");
}
if (!ref.scroll_jank_within_budget) {
  errors.push("fixture: scroll_jank_within_budget");
}
if (ref.arm64_present_hz_within_budget !== false) {
  errors.push("fixture: arm64_present should be false on Intel");
}
if (ref.intel_arm64_present_field_waiver !== true) {
  errors.push("fixture: intel waiver flag");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const n of [
  "CPF3_FLUIDITY_INTEL_ARM64_FIELD_WAIVER_CONTRACT",
  "intel_arm64_present_field_waiver",
  "cpf3_intel_arm64_present_field_waiver_on_x86_64",
]) {
  if (!lib.includes(n)) {
    errors.push(`lib.rs: ${n}`);
  }
}

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("cpf3-fluidity-intel-arm64-field-waiver-v1")) {
  errors.push("CPF3_FLUIDITY_100.md: waiver contract");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-intel-arm64-waiver: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf3-fluidity-intel-arm64-waiver: ok");