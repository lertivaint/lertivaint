#!/usr/bin/env node
/** CPF-7R-7 — CPF-7R-0…3 + CPF-7/C10 extensions program kapanış kapısı. */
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
  path.join(root, "crates/lertiva-shell/src/cpf7r7_signoff.rs"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes('SHELL_CPF7R7_SIGNOFF_CONTRACT: &str = "cpf7r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF7R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf7r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf7r_program_parity_status missing");
}
for (const field of ["cpf7_extensions_mv3_ready", "c10_extensions_competitor_ready"]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf7rProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPF7R7_SIGNOFF_CONTRACT = "cpf7r7-signoff-v1"')) {
  errors.push("main.js: CPF7R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf7r_program_parity_status")) {
  errors.push("main.js: cpf7r program bootstrap missing");
}
if (!mainJs.includes("dataset.cpf7rProgramReady")) {
  errors.push("main.js: cpf7rProgramReady marker missing");
}
for (const marker of ["dataset.cpf7ExtensionsMv3Ready", "dataset.c10ExtensionsCompetitorReady"]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("cpf7r7_competitor_contract_ready")) {
  errors.push("cpf7r7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF7R_PROGRAM_PHASES")) {
  errors.push("cpf7r7_signoff.rs: CPF7R_PROGRAM_PHASES missing");
}
if (!signoffRs.includes("cpf7_extensions_mv3")) {
  errors.push("cpf7r7_signoff.rs: cpf7_extensions_mv3 gate missing");
}
if (!signoffRs.includes("c10_extensions_competitor")) {
  errors.push("cpf7r7_signoff.rs: c10_extensions_competitor gate missing");
}
if (!signoffRs.includes(PROGRAM_WAVE)) {
  errors.push(`cpf7r7_signoff.rs: CPF7R_PROGRAM_LAST_WAVE must be ${PROGRAM_WAVE}`);
}

const fixture = path.join(root, "testdata/shell/cpf7r7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf7r7 fixture missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of ["cpf7_extensions_mv3", "c10_extensions_competitor"]) {
    if (!fx[key]) errors.push(`cpf7r7-signoff-fixture.json: ${key} must be true`);
  }
}

const e2e = path.join(root, "e2e/cpf7r7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf7r7 e2e missing");
} else {
  const e2eSrc = fs.readFileSync(e2e, "utf8");
  for (const needle of [
    "cpf7_extensions_mv3_ready",
    "c10_extensions_competitor_ready",
    PROGRAM_WAVE,
    "data-cpf7-extensions-mv3-ready",
  ]) {
    if (!e2eSrc.includes(needle)) {
      errors.push(`e2e/cpf7r7-program-signoff.spec.mjs: missing ${needle}`);
    }
  }
}

if (
  !fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-7R-7")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-7R-7 row missing");
}

for (const script of [
  "verify-cpf7-extensions-mv3.mjs",
  "verify-c10-extensions-competitor.mjs",
  "verify-cpf7r0-reference-catalog.mjs",
  "verify-cpf7r1-runtime-host-smoke.mjs",
  "verify-cpf7r2-sideload-signature.mjs",
  "verify-cpf7r3-golden-green.mjs",
]) {
  if (!fs.existsSync(path.join(root, `scripts/${script}`))) {
    errors.push(`missing ${script}`);
  }
}

if (errors.length) {
  console.error("verify-cpf7r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf7r7_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf7-extensions-mv3.mjs", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf7r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf7r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf7r7-program-signoff: ok");