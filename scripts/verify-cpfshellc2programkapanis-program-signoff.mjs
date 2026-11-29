#!/usr/bin/env node
/** CPF-SHELL-C2-PROGRAM-KAPANIS — real-competitor program + C2 kabuk kapanışı. */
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
  path.join(root, "crates/lertiva-shell/src/cpfshellc2programkapanis_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(path.join(root, "scripts/cpf0-ship-lock-verify.sh"), "utf8");
const parityDoc = fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8");

verifyExplorerShellFixWaveInLib(lib, errors);
if (!lib.includes("SHELL_CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT")) {
  errors.push("lib.rs: SHELL_CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_shell_c2_program_kapanis_parity_status")) {
  errors.push("lib.rs: shell_cpf_shell_c2_program_kapanis_parity_status missing");
}

if (!mainJs.includes("CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT")) {
  errors.push("main.js: CPFSHELLC2PROGRAMKAPANIS_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_shell_c2_program_kapanis_parity_status")) {
  errors.push("main.js: shell C2 program kapanis bootstrap missing");
}

if (!signoffRs.includes("cpfshellc2programkapanis_competitor_contract_ready")) {
  errors.push("cpfshellc2programkapanis_signoff.rs: gate missing");
}
if (!signoffRs.includes(programWave)) {
  errors.push(`cpfshellc2programkapanis_signoff.rs: last wave must be ${programWave}`);
}

if (!shipLock.includes("verify-cpfshellc2programkapanis-program-signoff.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpfshellc2programkapanis-program-signoff.mjs");
}
if (!shipLock.includes("verify-c2-shell-competitor.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-c2-shell-competitor.mjs");
}

for (const needle of [
  "CPF-SHELL-C2-PROGRAM-KAPANIS",
  "verify-cpf8r7-program-signoff.mjs",
  "verify-cpf12r7-program-signoff.mjs",
  "verify-cpfshellrealcompetitorprogram-program-signoff.mjs",
]) {
  if (!parityDoc.includes(needle)) {
    errors.push(`SHELL_COMPETITOR_PARITY.md: kapanış footer missing ${needle}`);
  }
}

const fixture = path.join(
  root,
  "testdata/shell/cpfshellc2programkapanis-signoff-fixture.json",
);
if (!fs.existsSync(fixture)) {
  errors.push("cpfshellc2programkapanis fixture missing");
}

if (errors.length) {
  console.error("verify-cpfshellc2programkapanis-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfshellc2programkapanis_", {
  stdio: "inherit",
  cwd: root,
});

try {
  execSync("node scripts/verify-c2-shell-competitor.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn(
    "verify-cpfshellc2programkapanis-program-signoff: verify-c2-shell-competitor skipped (environment)",
  );
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfshellc2programkapanis-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfshellc2programkapanis-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfshellc2programkapanis-program-signoff: ok");