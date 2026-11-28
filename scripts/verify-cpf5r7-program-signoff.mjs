#!/usr/bin/env node
/** CPF-5R-7 — CPF-5R-0…4 + CPF-5/C4 sandbox program kapanış kapısı. */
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
  path.join(root, "crates/lertiva-shell/src/cpf5r7_signoff.rs"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes('SHELL_CPF5R7_SIGNOFF_CONTRACT: &str = "cpf5r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF5R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf5r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf5r_program_parity_status missing");
}
for (const field of ["cpf5_sandbox_security_ready", "c4_sandbox_competitor_ready"]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf5rProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPF5R7_SIGNOFF_CONTRACT = "cpf5r7-signoff-v1"')) {
  errors.push("main.js: CPF5R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf5r_program_parity_status")) {
  errors.push("main.js: cpf5r program bootstrap missing");
}
if (!mainJs.includes("dataset.cpf5rProgramReady")) {
  errors.push("main.js: cpf5rProgramReady marker missing");
}
for (const marker of ["dataset.cpf5SandboxSecurityReady", "dataset.c4SandboxCompetitorReady"]) {
  if (!mainJs.includes(marker)) {
    errors.push(`main.js: missing ${marker}`);
  }
}

if (!signoffRs.includes("cpf5r7_competitor_contract_ready")) {
  errors.push("cpf5r7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF5R_PROGRAM_PHASES")) {
  errors.push("cpf5r7_signoff.rs: CPF5R_PROGRAM_PHASES missing");
}
if (!signoffRs.includes("cpf5_sandbox_security")) {
  errors.push("cpf5r7_signoff.rs: cpf5_sandbox_security gate missing");
}
if (!signoffRs.includes("c4_sandbox_competitor")) {
  errors.push("cpf5r7_signoff.rs: c4_sandbox_competitor gate missing");
}
if (!signoffRs.includes(PROGRAM_WAVE)) {
  errors.push(`cpf5r7_signoff.rs: CPF5R_PROGRAM_LAST_WAVE must be ${PROGRAM_WAVE}`);
}

const fixture = path.join(root, "testdata/shell/cpf5r7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf5r7 fixture missing");
} else {
  const fx = JSON.parse(fs.readFileSync(fixture, "utf8"));
  for (const key of ["cpf5_sandbox_security", "c4_sandbox_competitor"]) {
    if (!fx[key]) errors.push(`cpf5r7-signoff-fixture.json: ${key} must be true`);
  }
}

const e2e = path.join(root, "e2e/cpf5r7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf5r7 e2e missing");
} else {
  const e2eSrc = fs.readFileSync(e2e, "utf8");
  for (const needle of [
    "cpf5_sandbox_security_ready",
    "c4_sandbox_competitor_ready",
    PROGRAM_WAVE,
    "data-cpf5-sandbox-security-ready",
  ]) {
    if (!e2eSrc.includes(needle)) {
      errors.push(`e2e/cpf5r7-program-signoff.spec.mjs: missing ${needle}`);
    }
  }
}

if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-5R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-5R-7 row missing");
}

for (const script of [
  "verify-cpf5-sandbox-security.mjs",
  "verify-c4-sandbox-competitor.mjs",
  "verify-cpf5r0-sandbox-platform.mjs",
  "verify-cpf5r1-macos-sandbox.mjs",
  "verify-cpf5r2-windows-sandbox.mjs",
  "verify-cpf5r3-security-panel.mjs",
  "verify-cpf5r4-sdl-release.mjs",
]) {
  if (!fs.existsSync(path.join(root, `scripts/${script}`))) {
    errors.push(`missing ${script}`);
  }
}

if (errors.length) {
  console.error("verify-cpf5r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf5r7_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf5-sandbox-security.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-c4-sandbox-competitor.mjs", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf5r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf5r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf5r7-program-signoff: ok");