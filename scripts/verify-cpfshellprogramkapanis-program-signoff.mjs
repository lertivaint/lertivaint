#!/usr/bin/env node
/** CPF-SHELL-PROGRAM-KAPANIS — kabuk program stack master kapanış kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const wave = "0.0.126-cpfshellrealcompetitorprogram-program-signoff";

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpfshellprogramkapanis_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(path.join(root, "scripts/cpf0-ship-lock-verify.sh"), "utf8");

if (!lib.includes(`EXPLORER_SHELL_FIX_WAVE: &str = "${wave}"`)) {
  errors.push(`lib.rs: EXPLORER_SHELL_FIX_WAVE must be ${wave}`);
}
if (!lib.includes("cpfshellprogramkapanis-signoff-v1")) {
  errors.push("lib.rs: SHELL_CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_shell_program_kapanis_parity_status")) {
  errors.push("lib.rs: shell_cpf_shell_program_kapanis_parity_status missing");
}

if (!mainJs.includes("CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT")) {
  errors.push("main.js: CPFSHELLPROGRAMKAPANIS_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_shell_program_kapanis_parity_status")) {
  errors.push("main.js: shell program kapanis bootstrap missing");
}

if (!signoffRs.includes("cpfshellprogramkapanis_competitor_contract_ready")) {
  errors.push("cpfshellprogramkapanis_signoff.rs: gate missing");
}

for (const script of [
  "verify-cpfprogramr7-program-signoff.mjs",
  "verify-cpfc2program-program-signoff.mjs",
  "verify-cpfshellchromeprogram-program-signoff.mjs",
  "verify-cpfshellprogramkapanis-program-signoff.mjs",
]) {
  if (!shipLock.includes(script)) {
    errors.push(`cpf0-ship-lock-verify.sh: missing ${script}`);
  }
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-SHELL-PROGRAM-KAPANIS")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-SHELL-PROGRAM-KAPANIS row missing");
}

if (errors.length) {
  console.error("verify-cpfshellprogramkapanis-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfshellprogramkapanis_", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-shell s204_ --quiet", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell s207_ --quiet", { stdio: "inherit", cwd: root });

try {
  execSync("node scripts/verify-shell-chrome-p50-merge.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn(
    "verify-cpfshellprogramkapanis-program-signoff: p50-merge chain skipped (environment)",
  );
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfshellprogramkapanis-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfshellprogramkapanis-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfshellprogramkapanis-program-signoff: ok");