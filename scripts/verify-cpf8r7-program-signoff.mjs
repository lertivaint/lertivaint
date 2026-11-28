#!/usr/bin/env node
/** CPF-8R-7 — CPF-8R-0 + CPF-8/C11 DevTools program kapanış kapısı. */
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
  path.join(root, "crates/lertiva-shell/src/cpf8r7_signoff.rs"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes('SHELL_CPF8R7_SIGNOFF_CONTRACT: &str = "cpf8r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF8R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf8r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf8r_program_parity_status missing");
}
for (const field of [
  "cpf8_devtools_ready",
  "c11_devtools_competitor_ready",
  "aggregates_r0_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf8rProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPF8R7_SIGNOFF_CONTRACT = "cpf8r7-signoff-v1"')) {
  errors.push("main.js: CPF8R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf8r_program_parity_status")) {
  errors.push("main.js: cpf8r program bootstrap missing");
}
if (!mainJs.includes("dataset.cpf8rProgramReady")) {
  errors.push("main.js: cpf8rProgramReady marker missing");
}
for (const marker of ["dataset.cpf8DevtoolsReady", "dataset.c11DevtoolsCompetitorReady"]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("cpf8r7_competitor_contract_ready")) {
  errors.push("cpf8r7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF8R_PROGRAM_PHASES")) {
  errors.push("cpf8r7_signoff.rs: CPF8R_PROGRAM_PHASES missing");
}
if (!signoffRs.includes("cpf8_devtools")) {
  errors.push("cpf8r7_signoff.rs: cpf8_devtools gate missing");
}
if (!signoffRs.includes("c11_devtools_competitor")) {
  errors.push("cpf8r7_signoff.rs: c11_devtools_competitor gate missing");
}
if (!signoffRs.includes(PROGRAM_WAVE)) {
  errors.push(`cpf8r7_signoff.rs: CPF8R_PROGRAM_LAST_WAVE must be ${PROGRAM_WAVE}`);
}

const fixture = path.join(root, "testdata/shell/cpf8r7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf8r7 fixture missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of ["cpf8_devtools", "c11_devtools_competitor", "aggregates_r0"]) {
    if (!fx[key]) errors.push(`cpf8r7-signoff-fixture.json: ${key} must be true`);
  }
}

const e2e = path.join(root, "e2e/cpf8r7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf8r7 e2e missing");
} else {
  const e2eSrc = fs.readFileSync(e2e, "utf8");
  for (const needle of [
    "cpf8_devtools_ready",
    "c11_devtools_competitor_ready",
    PROGRAM_WAVE,
    "data-cpf8-devtools-ready",
  ]) {
    if (!e2eSrc.includes(needle)) {
      errors.push(`e2e/cpf8r7-program-signoff.spec.mjs: missing ${needle}`);
    }
  }
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
const parity = fs.readFileSync(shellDoc, "utf8");
if (!parity.includes("CPF-8R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-8R-7 row missing");
}

for (const script of [
  "verify-cpf8-devtools.mjs",
  "verify-c11-devtools-competitor.mjs",
  "verify-cpf8r0-devtools-catalog.mjs",
]) {
  if (!fs.existsSync(path.join(root, `scripts/${script}`))) {
    errors.push(`missing ${script}`);
  }
}

if (errors.length) {
  console.error("verify-cpf8r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf8r7_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf8-devtools.mjs", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf8r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf8r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf8r7-program-signoff: ok");