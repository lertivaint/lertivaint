#!/usr/bin/env node
/** CPF-7R-7 — CPF-7R-0…3 extensions program kapanış kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.106-cpf4r6-multi-window-resmoke";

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

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF7R7_SIGNOFF_CONTRACT: &str = "cpf7r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF7R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf7r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf7r_program_parity_status missing");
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

if (!signoffRs.includes("cpf7r7_competitor_contract_ready")) {
  errors.push("cpf7r7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF7R_PROGRAM_PHASES")) {
  errors.push("cpf7r7_signoff.rs: CPF7R_PROGRAM_PHASES missing");
}

if (!fs.existsSync(path.join(root, "testdata/shell/cpf7r7-signoff-fixture.json"))) {
  errors.push("cpf7r7 fixture missing");
}
if (!fs.existsSync(path.join(root, "e2e/cpf7r7-program-signoff.spec.mjs"))) {
  errors.push("cpf7r7 e2e missing");
}
if (
  !fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-7R-7")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-7R-7 row missing");
}

for (const script of [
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