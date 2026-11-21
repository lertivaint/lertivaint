#!/usr/bin/env node
/** CPF-4R-7 — CPF-4R-0…6 program kapanış kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const dailyRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r0_daily.rs"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r7_signoff.rs"),
  "utf8",
);

const wave = "0.0.106-cpf4r6-multi-window-resmoke";
if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF4R7_SIGNOFF_CONTRACT: &str = "cpf4r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf4r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf4r_program_parity_status missing");
}

if (!mainJs.includes('CPF4R7_SIGNOFF_CONTRACT = "cpf4r7-signoff-v1"')) {
  errors.push("main.js: CPF4R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf4r_program_parity_status")) {
  errors.push("main.js: shell_cpf4r_program_parity_status bootstrap missing");
}
if (!mainJs.includes("dataset.cpf4rProgramReady")) {
  errors.push("main.js: cpf4rProgramReady marker missing");
}

if (!dailyRs.includes('"multi_window"')) {
  errors.push("cpf4r0_daily.rs: multi_window golden flow missing");
}

if (!signoffRs.includes("cpf4r7_competitor_contract_ready")) {
  errors.push("cpf4r7_signoff.rs: cpf4r7_competitor_contract_ready missing");
}

const fixture = path.join(root, "testdata/shell/cpf4r7-signoff-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r7-signoff-fixture.json missing");
}

const e2e = path.join(root, "e2e/cpf4r7-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("e2e/cpf4r7-program-signoff.spec.mjs missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-7 row missing");
}

for (const script of [
  "verify-cpf4r0-shell-mac-daily.mjs",
  "verify-cpf4r1-omnibox.mjs",
  "verify-cpf4r2-tabs.mjs",
  "verify-cpf4r3-session.mjs",
  "verify-cpf4r4-profiles.mjs",
  "verify-cpf4r5-ui.mjs",
  "verify-cpf4r6-windows.mjs",
]) {
  const p = path.join(root, "scripts", script);
  if (!fs.existsSync(p)) {
    errors.push(`scripts/${script} missing (program prerequisites)`);
  }
}

if (errors.length) {
  console.error("verify-cpf4r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r7_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", {
    stdio: "pipe",
    cwd: root,
  });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf4r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf4r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf4r7-program-signoff: ok");