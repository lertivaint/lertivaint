#!/usr/bin/env node
/** CPF-SHELL-CHROME-PROGRAM (4.7) — chrome program complete + C2 stack kapanışı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { libRsConstValue } from "./rust-lib-const-value.mjs";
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
  path.join(root, "crates/lertiva-shell/src/cpfshellchromeprogram_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(
  path.join(root, "scripts/cpf0-ship-lock-verify.sh"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (
  !libRsConstValue(
    lib,
    "SHELL_CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT",
    "cpfshellchromeprogram-signoff-v1",
  )
) {
  errors.push("lib.rs: SHELL_CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_shell_chrome_program_parity_status")) {
  errors.push("lib.rs: shell_cpf_shell_chrome_program_parity_status missing");
}

if (!mainJs.includes('CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT = "cpfshellchromeprogram-signoff-v1"')) {
  errors.push("main.js: CPFSHELLCHROMEPROGRAM_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_shell_chrome_program_parity_status")) {
  errors.push("main.js: shell chrome program bootstrap missing");
}

if (!signoffRs.includes("cpfshellchromeprogram_competitor_contract_ready")) {
  errors.push("cpfshellchromeprogram_signoff.rs: gate missing");
}
if (!signoffRs.includes(programWave)) {
  errors.push(`cpfshellchromeprogram_signoff.rs: last wave must be ${programWave}`);
}

if (!shipLock.includes("verify-cpfshellchromeprogram-program-signoff.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpfshellchromeprogram-program-signoff.mjs");
}
if (!shipLock.includes("verify-cpfc2program-program-signoff.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpfc2program-program-signoff.mjs");
}

const fixture = path.join(root, "testdata/shell/cpfshellchromeprogram-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpfshellchromeprogram fixture missing");
}

const e2e = path.join(root, "e2e/cpfshellchromeprogram-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpfshellchromeprogram e2e missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
const parity = fs.readFileSync(shellDoc, "utf8");
if (!parity.includes("CPF-SHELL-CHROME-PROGRAM")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-SHELL-CHROME-PROGRAM row missing");
}
if (!parity.includes("verify-shell-chrome-program-complete")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: verify-shell-chrome-program-complete missing");
}

const programComplete = path.join(root, "scripts/verify-shell-chrome-program-complete.mjs");
if (!fs.existsSync(programComplete)) {
  errors.push("verify-shell-chrome-program-complete.mjs missing");
}

if (errors.length) {
  console.error("verify-cpfshellchromeprogram-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfshellchromeprogram_", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell s207_ --quiet", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfshellchromeprogram-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfshellchromeprogram-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfshellchromeprogram-program-signoff: ok");