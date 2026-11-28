#!/usr/bin/env node
/** CPF-12R-7 — mobil ship gate + CPF-12 / C12 program kapanış kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { verifyExplorerShellFixWaveInLib } from "./lib/explorer-shell-fix-wave.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const PROGRAM_WAVE = "0.0.128-cpfshellb2programkapanis-program-signoff";

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf12r7_signoff.rs"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes('SHELL_CPF12R7_SIGNOFF_CONTRACT: &str = "cpf12r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF12R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf12r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf12r_program_parity_status missing");
}
for (const field of [
  "cpf12_mobile_ready",
  "c12_mobile_competitor_ready",
  "cpf12r0_ship_ready",
  "aggregates_r0_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf12rProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPF12R7_SIGNOFF_CONTRACT = "cpf12r7-signoff-v1"')) {
  errors.push("main.js: CPF12R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf12r_program_parity_status")) {
  errors.push("main.js: cpf12r program bootstrap missing");
}
if (!mainJs.includes("dataset.cpf12rProgramReady")) {
  errors.push("main.js: cpf12rProgramReady marker missing");
}
for (const marker of [
  "dataset.cpf12MobileProgramReady",
  "dataset.c12MobileCompetitorReady",
  "dataset.cpf12r0ShipReady",
]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("cpf12r7_competitor_contract_ready")) {
  errors.push("cpf12r7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF12R_PROGRAM_PHASES")) {
  errors.push("cpf12r7_signoff.rs: CPF12R_PROGRAM_PHASES missing");
}
if (!signoffRs.includes("cpf12_mobile")) {
  errors.push("cpf12r7_signoff.rs: cpf12_mobile gate missing");
}
if (!signoffRs.includes("c12_mobile_competitor")) {
  errors.push("cpf12r7_signoff.rs: c12_mobile_competitor gate missing");
}
if (!signoffRs.includes(PROGRAM_WAVE)) {
  errors.push(`cpf12r7_signoff.rs: CPF12R_PROGRAM_LAST_WAVE must be ${PROGRAM_WAVE}`);
}

const fixture = path.join(root, "testdata/shell/cpf12r7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf12r7 fixture missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of ["cpf12_mobile", "c12_mobile_competitor", "aggregates_r0"]) {
    if (!fx[key]) errors.push(`cpf12r7-signoff-fixture.json: ${key} must be true`);
  }
}

const e2e = path.join(root, "e2e/cpf12r7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf12r7 e2e missing");
} else {
  const e2eSrc = fs.readFileSync(e2e, "utf8");
  for (const needle of [
    "cpf12_mobile_ready",
    "c12_mobile_competitor_ready",
    PROGRAM_WAVE,
    "data-cpf12-mobile-program-ready",
  ]) {
    if (!e2eSrc.includes(needle)) {
      errors.push(`e2e/cpf12r7-program-signoff.spec.mjs: missing ${needle}`);
    }
  }
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
const parity = fs.readFileSync(shellDoc, "utf8");
if (!parity.includes("CPF-12R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-12R-7 row missing");
}

for (const script of ["verify-cpf12-mobile.mjs", "verify-c12-mobile-competitor.mjs"]) {
  if (!fs.existsSync(path.join(root, `scripts/${script}`))) {
    errors.push(`missing ${script}`);
  }
}

if (errors.length) {
  console.error("verify-cpf12r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf12r7_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf12-mobile.mjs", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf12r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf12r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf12r7-program-signoff: ok");