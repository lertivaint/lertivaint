#!/usr/bin/env node
/** CPF-2R-10 — OSR → GPU %100 program kapanış (R-0…R-9 + C5/P100). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-program-complete.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: program-complete verify");
}
for (const marker of [
  "data-cpf2-osr-p100-parity-percent",
  "data-cpf2-osr-platform-roster-percent",
  "data-cpf2-osr-chain-contract-percent",
  "data-cpf2-osr-program-ready",
]) {
  if (!plan.includes(marker)) {
    errors.push(`CPF2_OSR_GPU_100.md: ${marker}`);
  }
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/cpf2_osr_signoff.rs"),
  "utf8",
);

if (!lib.includes('SHELL_CPF2_OSR_PROGRAM_CONTRACT: &str = "cpf2-osr-program-complete-v1"')) {
  errors.push("lib.rs: SHELL_CPF2_OSR_PROGRAM_CONTRACT");
}
if (!lib.includes("shell_cpf2_osr_program_parity_status")) {
  errors.push("lib.rs: shell_cpf2_osr_program_parity_status");
}

if (!mainJs.includes('CPF2_OSR_PROGRAM_COMPLETE_CONTRACT = "cpf2-osr-program-complete-v1"')) {
  errors.push("main.js: CPF2_OSR_PROGRAM_COMPLETE_CONTRACT");
}
if (!mainJs.includes("shell_cpf2_osr_program_parity_status")) {
  errors.push("main.js: cpf2 osr bootstrap");
}
for (const marker of [
  "dataset.cpf2OsrP100ParityPercent",
  "dataset.cpf2OsrPlatformRosterPercent",
  "dataset.cpf2OsrChainContractPercent",
  "dataset.cpf2OsrProgramReady",
]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("osr_competitor_gate")) {
  errors.push("cpf2_osr_signoff.rs: osr_competitor_gate");
}

const fixture = path.join(root, "testdata/osr/cpf2-osr-program-complete-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf2-osr-program-complete-fixture.json missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of [
    "aggregates_r0_through_r9",
    "program_complete_gate",
    "c5_osr_competitor",
  ]) {
    if (!fx[key]) errors.push(`fixture: ${key}`);
  }
}

const e2e = path.join(root, "e2e/cpf2-osr-program-complete.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf2-osr-program-complete.spec.mjs missing");
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-program-complete: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

const waveScripts = [
  "verify-cpf2-osr-100-r0.mjs",
  "verify-cpf2-osr-100-r1.mjs",
  "verify-cpf2-osr-100-r2.mjs",
  "verify-cpf2-osr-100-r3.mjs",
  "verify-cpf2-osr-100-r4.mjs",
  "verify-cpf2-osr-100-r5.mjs",
  "verify-cpf2-osr-100-r6.mjs",
  "verify-cpf2-osr-100-r7.mjs",
  "verify-cpf2-osr-100-r8.mjs",
  "verify-cpf2-osr-100-r9.mjs",
];

for (const script of waveScripts) {
  try {
    execSync(`node scripts/${script}`, { cwd: root, stdio: "pipe" });
  } catch (e) {
    console.error(`verify-cpf2-osr-100-program-complete: FAIL — ${script}`);
    console.error(String(e.stderr || e.stdout || e));
    process.exit(1);
  }
}

try {
  execSync("cargo test -p lertiva-bridge osr_competitor_gate --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf2-osr-100-program-complete: FAIL — osr_competitor_gate");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

execSync("node scripts/verify-c5-osr-competitor.mjs", { cwd: root, stdio: "inherit" });
execSync("node scripts/verify-osr-p100-parity-signoff.mjs", { cwd: root, stdio: "inherit" });
console.log("verify-cpf2-osr-100-program-complete: ok");