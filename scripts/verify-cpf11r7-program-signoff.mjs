#!/usr/bin/env node
/** CPF-11R-7 — Lertiva Zip/Arc/Page + CPF-11 / C6 program kapanış kapısı. */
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
  path.join(root, "crates/lertiva-shell/src/cpf11r7_signoff.rs"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes('SHELL_CPF11R7_SIGNOFF_CONTRACT: &str = "cpf11r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF11R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf11r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf11r_program_parity_status missing");
}
for (const field of [
  "cpf11_lertiva_ready",
  "c6_lertiva_competitor_ready",
  "cpf11r0_zip_arc_page_ready",
  "aggregates_r0_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf11rProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPF11R7_SIGNOFF_CONTRACT = "cpf11r7-signoff-v1"')) {
  errors.push("main.js: CPF11R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf11r_program_parity_status")) {
  errors.push("main.js: cpf11r program bootstrap missing");
}
if (!mainJs.includes("dataset.cpf11rProgramReady")) {
  errors.push("main.js: cpf11rProgramReady marker missing");
}
for (const marker of [
  "dataset.cpf11LertivaIntegrationReady",
  "dataset.c6LertivaCompetitorReady",
  "dataset.cpf11r0ZipArcPageReady",
]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("cpf11r7_competitor_contract_ready")) {
  errors.push("cpf11r7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF11R_PROGRAM_PHASES")) {
  errors.push("cpf11r7_signoff.rs: CPF11R_PROGRAM_PHASES missing");
}
if (!signoffRs.includes("cpf11_lertiva")) {
  errors.push("cpf11r7_signoff.rs: cpf11_lertiva gate missing");
}
if (!signoffRs.includes("c6_lertiva_competitor")) {
  errors.push("cpf11r7_signoff.rs: c6_lertiva_competitor gate missing");
}
if (!signoffRs.includes(PROGRAM_WAVE)) {
  errors.push(`cpf11r7_signoff.rs: CPF11R_PROGRAM_LAST_WAVE must be ${PROGRAM_WAVE}`);
}

const fixture = path.join(root, "testdata/shell/cpf11r7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf11r7 fixture missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of ["cpf11_lertiva", "c6_lertiva_competitor", "aggregates_r0"]) {
    if (!fx[key]) errors.push(`cpf11r7-signoff-fixture.json: ${key} must be true`);
  }
}

const e2e = path.join(root, "e2e/cpf11r7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf11r7 e2e missing");
} else {
  const e2eSrc = fs.readFileSync(e2e, "utf8");
  for (const needle of [
    "cpf11_lertiva_ready",
    "c6_lertiva_competitor_ready",
    PROGRAM_WAVE,
    "data-cpf11-lertiva-integration-ready",
  ]) {
    if (!e2eSrc.includes(needle)) {
      errors.push(`e2e/cpf11r7-program-signoff.spec.mjs: missing ${needle}`);
    }
  }
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
const parity = fs.readFileSync(shellDoc, "utf8");
if (!parity.includes("CPF-11R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-11R-7 row missing");
}

for (const script of [
  "verify-cpf11-lertiva-integration.mjs",
  "verify-c6-lertiva-competitor.mjs",
]) {
  if (!fs.existsSync(path.join(root, `scripts/${script}`))) {
    errors.push(`missing ${script}`);
  }
}

if (errors.length) {
  console.error("verify-cpf11r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf11r7_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf11-lertiva-integration.mjs", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf11r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf11r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf11r7-program-signoff: ok");