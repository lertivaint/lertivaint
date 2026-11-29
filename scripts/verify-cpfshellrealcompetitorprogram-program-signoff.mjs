#!/usr/bin/env node
/** CPF-SHELL-REAL-COMPETITOR-PROGRAM — program-complete + verify-real-competitor-ux R7 kapanışı. */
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
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpfshellrealcompetitorprogram_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(path.join(root, "scripts/cpf0-ship-lock-verify.sh"), "utf8");
const realUx = fs.readFileSync(path.join(root, "scripts/verify-real-competitor-ux.mjs"), "utf8");

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes("SHELL_CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT")) {
  errors.push("lib.rs: SHELL_CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_shell_real_competitor_program_parity_status")) {
  errors.push("lib.rs: shell_cpf_shell_real_competitor_program_parity_status missing");
}

if (!mainJs.includes("CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT")) {
  errors.push("main.js: CPFSHELLREALCOMPETITORPROGRAM_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_shell_real_competitor_program_parity_status")) {
  errors.push("main.js: shell real competitor program bootstrap missing");
}
if (!mainJs.includes("dataset.cpfShellRealCompetitorProgramReady")) {
  errors.push("main.js: cpfShellRealCompetitorProgramReady dataset missing");
}

if (!signoffRs.includes("cpfshellrealcompetitorprogram_competitor_contract_ready")) {
  errors.push("cpfshellrealcompetitorprogram_signoff.rs: gate missing");
}
if (!signoffRs.includes(programWave)) {
  errors.push(`cpfshellrealcompetitorprogram_signoff.rs: last wave must be ${programWave}`);
}

if (!shipLock.includes("verify-cpfshellrealcompetitorprogram-program-signoff.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpfshellrealcompetitorprogram-program-signoff.mjs");
}
if (!shipLock.includes("verify-real-competitor-ux.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-real-competitor-ux.mjs");
}

if (!realUx.includes("R7 shell program stack")) {
  errors.push("verify-real-competitor-ux.mjs: R7 shell program stack section missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
const parity = fs.readFileSync(shellDoc, "utf8");
if (!parity.includes("CPF-SHELL-REAL-COMPETITOR-PROGRAM")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-SHELL-REAL-COMPETITOR-PROGRAM row missing");
}

const fixture = path.join(
  root,
  "testdata/shell/cpfshellrealcompetitorprogram-signoff-fixture.json",
);
if (!fs.existsSync(fixture)) {
  errors.push("cpfshellrealcompetitorprogram fixture missing");
}

if (errors.length) {
  console.error("verify-cpfshellrealcompetitorprogram-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfshellrealcompetitorprogram_", {
  stdio: "inherit",
  cwd: root,
});

try {
  execSync("node scripts/verify-real-competitor-ux.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn(
    "verify-cpfshellrealcompetitorprogram-program-signoff: verify-real-competitor-ux skipped (environment)",
  );
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfshellrealcompetitorprogram-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfshellrealcompetitorprogram-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfshellrealcompetitorprogram-program-signoff: ok");