#!/usr/bin/env node
/** CPF-PROGRAM-R-7 — CPF-4…12 program R-7 master kapanış kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const programR7Wave = "0.0.128-cpfshellb2programkapanis-program-signoff";

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpfprogramr7_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(
  path.join(root, "scripts/cpf0-ship-lock-verify.sh"),
  "utf8",
);

const waveMatch =
  lib.match(/EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*\n\s*"([^"]+)"/) ||
  lib.match(/EXPLORER_SHELL_FIX_WAVE:\s*&str\s*=\s*"([^"]+)"/);
const uiMatch =
  lib.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*\n\s*"([^"]+)"/) ||
  lib.match(/SHELL_UI_MAIN_CACHE_QUERY:\s*&str\s*=\s*"([^"]+)"/);
if (!waveMatch) {
  errors.push("lib.rs: EXPLORER_SHELL_FIX_WAVE missing");
} else if (!uiMatch) {
  errors.push("lib.rs: SHELL_UI_MAIN_CACHE_QUERY missing");
} else if (waveMatch[1] !== uiMatch[1]) {
  errors.push(
    `lib.rs: EXPLORER_SHELL_FIX_WAVE must match SHELL_UI_MAIN_CACHE_QUERY (got wave=${waveMatch[1]} ui=${uiMatch[1]})`,
  );
}
if (!lib.includes('SHELL_CPFPROGRAMR7_SIGNOFF_CONTRACT: &str = "cpfprogramr7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPFPROGRAMR7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_program_r7_parity_status")) {
  errors.push("lib.rs: shell_cpf_program_r7_parity_status missing");
}
for (const field of [
  "cpf_program_r7_ready",
  "aggregates_cpf4_through_cpf12_ready",
  "cpf12r_program_ready",
  "cpf4r_program_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpfProgramR7ParityStatus missing ${field}`);
  }
}

if (!mainJs.includes('CPFPROGRAMR7_SIGNOFF_CONTRACT = "cpfprogramr7-signoff-v1"')) {
  errors.push("main.js: CPFPROGRAMR7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_program_r7_parity_status")) {
  errors.push("main.js: cpf program R-7 bootstrap missing");
}
if (!mainJs.includes("dataset.cpfProgramR7Ready")) {
  errors.push("main.js: cpfProgramR7Ready marker missing");
}

if (!signoffRs.includes("cpfprogramr7_competitor_contract_ready")) {
  errors.push("cpfprogramr7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF_PROGRAM_R7_TARGETS")) {
  errors.push("cpfprogramr7_signoff.rs: CPF_PROGRAM_R7_TARGETS missing");
}
if (!signoffRs.includes(programR7Wave)) {
  errors.push(
    `cpfprogramr7_signoff.rs: CPF_PROGRAM_R7_LAST_WAVE must be ${programR7Wave}`,
  );
}

for (const script of [
  "verify-cpf4r7-program-signoff.mjs",
  "verify-cpf12r7-program-signoff.mjs",
]) {
  if (!shipLock.includes(script)) {
    errors.push(`cpf0-ship-lock-verify.sh: missing ${script}`);
  }
}
if (!shipLock.includes("verify-cpfprogramr7-program-signoff.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpfprogramr7-program-signoff.mjs");
}
if (!shipLock.includes("verify-cpf-intel-field-program-chain.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpf-intel-field-program-chain.mjs");
}

const fixture = path.join(root, "testdata/shell/cpfprogramr7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpfprogramr7 fixture missing");
}

const e2e = path.join(root, "e2e/cpfprogramr7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpfprogramr7 e2e missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-PROGRAM-R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-PROGRAM-R-7 row missing");
}

if (errors.length) {
  console.error("verify-cpfprogramr7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfprogramr7_", { stdio: "inherit", cwd: root });

const programComplete = path.join(root, "scripts/verify-shell-chrome-program-complete.mjs");
if (!fs.existsSync(programComplete)) {
  errors.push("verify-shell-chrome-program-complete.mjs missing");
} else {
  const completeSrc = fs.readFileSync(programComplete, "utf8");
  for (const needle of [
    "verify-shell-chrome-p50-merge.mjs",
    "verify-cpf2-cpf3-tab-sync-bridge.mjs",
    "verify-c2-shell-competitor.mjs",
  ]) {
    if (!completeSrc.includes(needle)) {
      errors.push(`verify-shell-chrome-program-complete.mjs: missing ${needle}`);
    }
  }
}
if (errors.length) {
  console.error("verify-cpfprogramr7-program-signoff: FAIL (post-test)");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfprogramr7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfprogramr7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfprogramr7-program-signoff: ok");