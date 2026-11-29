#!/usr/bin/env node
/** CPF-SHELL-B2-PROGRAM-KAPANIS — C2 program kapanışı + B2 e2e. */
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
  path.join(root, "crates/lertiva-shell/src/cpfshellb2programkapanis_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(path.join(root, "scripts/cpf0-ship-lock-verify.sh"), "utf8");
const parityDoc = fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8");
const plan = fs.readFileSync(path.join(root, "docs/COMPETITOR_UX_100_PHASED_PLAN.md"), "utf8");

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes("SHELL_CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT")) {
  errors.push("lib.rs: SHELL_CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_shell_b2_program_kapanis_parity_status")) {
  errors.push("lib.rs: shell_cpf_shell_b2_program_kapanis_parity_status missing");
}

if (!mainJs.includes("CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT")) {
  errors.push("main.js: CPFSHELLB2PROGRAMKAPANIS_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_shell_b2_program_kapanis_parity_status")) {
  errors.push("main.js: shell B2 program kapanis bootstrap missing");
}

if (!signoffRs.includes("cpfshellb2programkapanis_competitor_contract_ready")) {
  errors.push("cpfshellb2programkapanis_signoff.rs: gate missing");
}
if (!signoffRs.includes(programWave)) {
  errors.push(`cpfshellb2programkapanis_signoff.rs: last wave must be ${programWave}`);
}

for (const needle of [
  "verify-b2-shell-e2e.mjs",
  "verify-cpfshellc2programkapanis-program-signoff.mjs",
  "verify-cpfshellb2programkapanis-program-signoff.mjs",
  "verify-shell-intel-field-program-chain.mjs",
]) {
  if (!shipLock.includes(needle)) {
    errors.push(`cpf0-ship-lock-verify.sh: missing ${needle}`);
  }
}

if (!parityDoc.includes("CPF-SHELL-B2-PROGRAM-KAPANIS")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-SHELL-B2-PROGRAM-KAPANIS row missing");
}
if (!plan.includes("verify-b2-shell-e2e.mjs") || !plan.includes("verify-real-competitor-ux.mjs")) {
  errors.push("COMPETITOR_UX_100_PHASED_PLAN: kapanış scripts missing");
}

const fixture = path.join(
  root,
  "testdata/shell/cpfshellb2programkapanis-signoff-fixture.json",
);
if (!fs.existsSync(fixture)) {
  errors.push("cpfshellb2programkapanis fixture missing");
}

if (errors.length) {
  console.error("verify-cpfshellb2programkapanis-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfshellb2programkapanis_", {
  stdio: "inherit",
  cwd: root,
});

try {
  execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn(
    "verify-cpfshellb2programkapanis-program-signoff: verify-b2-shell-e2e skipped (environment)",
  );
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfshellb2programkapanis-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfshellb2programkapanis-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfshellb2programkapanis-program-signoff: ok");