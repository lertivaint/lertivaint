#!/usr/bin/env node
/** CPF-1R-10 — CEF motor %100 program kapanış (R-2…R-9 + C3). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF1_CEF_MOTOR_100.md"), "utf8");
if (!plan.includes("verify-cpf1-cef-motor-100-program-complete.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: program-complete verify");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/cpf1_motor_signoff.rs"),
  "utf8",
);

if (!lib.includes('SHELL_CPF1_MOTOR_PROGRAM_CONTRACT: &str = "cpf1-motor-program-complete-v1"')) {
  errors.push("lib.rs: SHELL_CPF1_MOTOR_PROGRAM_CONTRACT missing");
}
if (!lib.includes("shell_cpf1_motor_program_parity_status")) {
  errors.push("lib.rs: shell_cpf1_motor_program_parity_status missing");
}

if (!mainJs.includes('CPF1_MOTOR_PROGRAM_COMPLETE_CONTRACT = "cpf1-motor-program-complete-v1"')) {
  errors.push("main.js: CPF1_MOTOR_PROGRAM_COMPLETE_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf1_motor_program_parity_status")) {
  errors.push("main.js: cpf1 motor bootstrap missing");
}
for (const marker of [
  "dataset.cpf1CefMotorGoldenPercent",
  "dataset.cpf1CefMotorPlatformParityPercent",
  "dataset.cpf1CefMotorStabilityPercent",
  "dataset.cpf1MotorProgramReady",
]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("cef_motor_competitor_gate")) {
  errors.push("cpf1_motor_signoff.rs: cef_motor_competitor_gate missing");
}
if (!signoffRs.includes("cpf1_motor_program_complete_ready")) {
  errors.push("cpf1_motor_signoff.rs: program complete gate missing");
}

const fixture = path.join(root, "testdata/cef/cpf1-motor-program-complete-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf1-motor-program-complete-fixture.json missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of [
    "aggregates_r2_through_r9",
    "program_complete_gate",
    "c3_cef_competitor",
  ]) {
    if (!fx[key]) errors.push(`fixture: ${key} must be true`);
  }
  for (const [key, val] of [
    ["golden_percent", 100],
    ["platform_parity_percent", 100],
    ["stability_percent", 100],
  ]) {
    if (fx[key] !== val) errors.push(`fixture: ${key} must be ${val}`);
  }
}

const e2e = path.join(root, "e2e/cpf1-motor-program-complete.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf1-motor-program-complete.spec.mjs missing");
} else {
  const e2eSrc = fs.readFileSync(e2e, "utf8");
  for (const needle of [
    "data-cpf1-cef-motor-golden-percent",
    "data-cpf1-cef-motor-platform-parity-percent",
    "data-cpf1-cef-motor-stability-percent",
    "data-cpf1-motor-program-ready",
  ]) {
    if (!e2eSrc.includes(needle)) {
      errors.push(`e2e: missing ${needle}`);
    }
  }
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-program-complete: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

const waveScripts = [
  "verify-cpf1-cef-motor-100-r2.mjs",
  "verify-cpf1-cef-motor-100-r3.mjs",
  "verify-cpf1-cef-motor-100-r4.mjs",
  "verify-cpf1-cef-motor-100-r5.mjs",
  "verify-cpf1-cef-motor-100-r6.mjs",
  "verify-cpf1-cef-motor-100-r7.mjs",
  "verify-cpf1-cef-motor-100-r8.mjs",
  "verify-cpf1-cef-motor-100-r9.mjs",
];

for (const script of waveScripts) {
  try {
    execSync(`node scripts/${script}`, { cwd: root, stdio: "pipe" });
  } catch (e) {
    console.error(`verify-cpf1-cef-motor-100-program-complete: FAIL — ${script}`);
    console.error(String(e.stderr || e.stdout || e));
    process.exit(1);
  }
}

try {
  execSync("cargo test -p lertiva-bridge cef_motor_competitor_gate --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf1-cef-motor-100-program-complete: FAIL — cef_motor_competitor_gate");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

execSync("node scripts/verify-c3-cef-competitor.mjs", { cwd: root, stdio: "inherit" });
console.log("verify-cpf1-cef-motor-100-program-complete: ok");