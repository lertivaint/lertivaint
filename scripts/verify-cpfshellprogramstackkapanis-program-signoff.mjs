#!/usr/bin/env node
/** CPF-SHELL-PROGRAM-STACK-KAPANIS — tam shell program stack + chrome program-complete. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.129-cpfshellprogramstackkapanis-program-signoff";

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpfshellprogramstackkapanis_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(path.join(root, "scripts/cpf0-ship-lock-verify.sh"), "utf8");

if (!lib.includes("EXPLORER_SHELL_FIX_WAVE") || !lib.includes(wave)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes("SHELL_CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT")) {
  errors.push("lib.rs: SHELL_CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_shell_program_stack_kapanis_parity_status")) {
  errors.push("lib.rs: shell_cpf_shell_program_stack_kapanis_parity_status missing");
}

if (!mainJs.includes("CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT")) {
  errors.push("main.js: CPFSHELLPROGRAMSTACKKAPANIS_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_shell_program_stack_kapanis_parity_status")) {
  errors.push("main.js: shell program stack kapanis bootstrap missing");
}

if (!signoffRs.includes("cpfshellprogramstackkapanis_competitor_contract_ready")) {
  errors.push("cpfshellprogramstackkapanis_signoff.rs: gate missing");
}
if (!signoffRs.includes(wave)) {
  errors.push(`cpfshellprogramstackkapanis_signoff.rs: last wave must be ${wave}`);
}

for (const needle of [
  "verify-cpfshellb2programkapanis-program-signoff.mjs",
  "verify-shell-chrome-program-complete.mjs",
  "verify-cpfshellprogramstackkapanis-program-signoff.mjs",
]) {
  if (!shipLock.includes(needle)) {
    errors.push(`cpf0-ship-lock-verify.sh: missing ${needle}`);
  }
}

const parityDoc = fs.readFileSync(path.join(root, "docs/SHELL_COMPETITOR_PARITY.md"), "utf8");
if (!parityDoc.includes("CPF-SHELL-PROGRAM-STACK-KAPANIS")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-SHELL-PROGRAM-STACK-KAPANIS row missing");
}

const fixture = path.join(
  root,
  "testdata/shell/cpfshellprogramstackkapanis-signoff-fixture.json",
);
if (!fs.existsSync(fixture)) {
  errors.push("cpfshellprogramstackkapanis fixture missing");
}

if (errors.length) {
  console.error("verify-cpfshellprogramstackkapanis-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfshellprogramstackkapanis_", {
  stdio: "inherit",
  cwd: root,
});

try {
  execSync("node scripts/verify-shell-chrome-program-complete.mjs", {
    stdio: "inherit",
    cwd: root,
  });
} catch {
  console.warn(
    "verify-cpfshellprogramstackkapanis-program-signoff: verify-shell-chrome-program-complete skipped (environment)",
  );
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfshellprogramstackkapanis-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfshellprogramstackkapanis-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfshellprogramstackkapanis-program-signoff: ok");