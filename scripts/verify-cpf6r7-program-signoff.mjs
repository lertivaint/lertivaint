#!/usr/bin/env node
/** CPF-6R-7 — CPF-6R-0…4 web compat program kapanış kapısı. */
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
  path.join(root, "crates/lertiva-shell/src/cpf6r7_signoff.rs"),
  "utf8",
);

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes('SHELL_CPF6R7_SIGNOFF_CONTRACT: &str = "cpf6r7-signoff-v1"')) {
  errors.push("lib.rs: SHELL_CPF6R7_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf6r_program_parity_status")) {
  errors.push("lib.rs: shell_cpf6r_program_parity_status missing");
}

if (!mainJs.includes('CPF6R7_SIGNOFF_CONTRACT = "cpf6r7-signoff-v1"')) {
  errors.push("main.js: CPF6R7_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf6r_program_parity_status")) {
  errors.push("main.js: cpf6r program bootstrap missing");
}
if (!mainJs.includes("dataset.cpf6rProgramReady")) {
  errors.push("main.js: cpf6rProgramReady marker missing");
}

if (!signoffRs.includes("cpf6r7_competitor_contract_ready")) {
  errors.push("cpf6r7_signoff.rs: gate missing");
}
if (!signoffRs.includes("CPF6R_PROGRAM_PHASES")) {
  errors.push("cpf6r7_signoff.rs: CPF6R_PROGRAM_PHASES missing");
}

if (!fs.existsSync(path.join(root, "testdata/shell/cpf6r7-signoff-fixture.json"))) {
  errors.push("cpf6r7 fixture missing");
}
if (!fs.existsSync(path.join(root, "e2e/cpf6r7-program-signoff.spec.mjs"))) {
  errors.push("cpf6r7 e2e missing");
}
if (!fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8").includes("CPF-6R-7")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-6R-7 row missing");
}

for (const script of [
  "verify-cpf6r0-web-compat-catalog.mjs",
  "verify-cpf6r1-golden-smoke.mjs",
  "verify-cpf6r2-breakage-report.mjs",
  "verify-cpf6r3-wpt-subset.mjs",
  "verify-cpf6r4-golden-fifty.mjs",
]) {
  if (!fs.existsSync(path.join(root, `scripts/${script}`))) {
    errors.push(`missing ${script}`);
  }
}

if (errors.length) {
  console.error("verify-cpf6r7-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf6r7_", { stdio: "inherit", cwd: root });

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf6r7-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf6r7-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpf6r7-program-signoff: ok");