#!/usr/bin/env node
/** CPF-C2-PROGRAM — kabuk C2 + PROGRAM-R-7 rakip program kapanış kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { verifyExplorerShellFixWaveInLib } from "./lib/explorer-shell-fix-wave.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const programWave = "0.0.128-cpfshellb2programkapanis-program-signoff";

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpfc2program_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(
  path.join(root, "scripts/cpf0-ship-lock-verify.sh"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes('SHELL_CPFC2PROGRAM_SIGNOFF_CONTRACT: &str = "cpfc2program-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPFC2PROGRAM_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_c2_program_parity_status")) {
  errors.push("lib.rs: shell_cpf_c2_program_parity_status missing");
}
for (const field of [
  "cpf_c2_program_ready",
  "c2_shell_competitor_ready",
  "real_competitor_r7_program_ready",
  "cpf_program_r7_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpfC2ProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPFC2PROGRAM_SIGNOFF_CONTRACT = "cpfc2program-signoff-v1"')) {
  errors.push("main.js: CPFC2PROGRAM_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_c2_program_parity_status")) {
  errors.push("main.js: cpf C2 program bootstrap missing");
}
if (!mainJs.includes("dataset.cpfC2ProgramReady")) {
  errors.push("main.js: cpfC2ProgramReady marker missing");
}

if (!signoffRs.includes("cpfc2program_competitor_contract_ready")) {
  errors.push("cpfc2program_signoff.rs: gate missing");
}
if (!signoffRs.includes(programWave)) {
  errors.push(`cpfc2program_signoff.rs: CPF_C2_PROGRAM_LAST_WAVE must be ${programWave}`);
}

if (!shipLock.includes("verify-cpfc2program-program-signoff.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpfc2program-program-signoff.mjs");
}
if (!shipLock.includes("verify-cpfprogramr7-program-signoff.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpfprogramr7-program-signoff.mjs");
}

const fixture = path.join(root, "testdata/shell/cpfc2program-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpfc2program fixture missing");
}

const e2e = path.join(root, "e2e/cpfc2program-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpfc2program e2e missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-C2-PROGRAM")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-C2-PROGRAM row missing");
}

const realUx = fs.readFileSync(path.join(root, "scripts/verify-real-competitor-ux.mjs"), "utf8");
if (!realUx.includes("R7 program master")) {
  errors.push("verify-real-competitor-ux.mjs: R7 program section missing");
}

if (errors.length) {
  console.error("verify-cpfc2program-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfc2program_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-real-competitor-ux.mjs", { stdio: "inherit", cwd: root });

const c2Script = path.join(root, "scripts/verify-c2-shell-competitor.mjs");
if (!fs.existsSync(c2Script)) {
  errors.push("verify-c2-shell-competitor.mjs missing");
} else {
  const c2Src = fs.readFileSync(c2Script, "utf8");
  for (const needle of ["verify-b2-shell-e2e.mjs", "c2_shell_competitor_gate"]) {
    if (!c2Src.includes(needle)) {
      errors.push(`verify-c2-shell-competitor.mjs: missing ${needle}`);
    }
  }
}
if (errors.length) {
  console.error("verify-cpfc2program-program-signoff: FAIL (post-test)");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfc2program-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfc2program-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfc2program-program-signoff: ok");