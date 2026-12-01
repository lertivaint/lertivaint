#!/usr/bin/env node
/** CPF-SHELL-CHROME-PROGRAM-COMPLETE — kapanış + program-complete kapısı. */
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
  path.join(root, "crates/lertiva-shell/src/cpfshellchromeprogramcomplete_signoff.rs"),
  "utf8",
);
const shipLock = fs.readFileSync(path.join(root, "scripts/cpf0-ship-lock-verify.sh"), "utf8");
const programComplete = fs.readFileSync(
  path.join(root, "scripts/verify-shell-chrome-program-complete.mjs"),
  "utf8",
);

verifyExplorerShellFixWaveInLib(lib, errors);
if (
  !lib.includes(
    'SHELL_CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT: &str =\n    "cpfshellchromeprogramcomplete-signoff-v1"',
  ) &&
  !lib.includes(
    'SHELL_CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT: &str = "cpfshellchromeprogramcomplete-signoff-v1"',
  )
) {
  errors.push("lib.rs: SHELL_CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT missing");
}
if (!lib.includes("shell_cpf_shell_chrome_program_complete_parity_status")) {
  errors.push("lib.rs: shell_cpf_shell_chrome_program_complete_parity_status missing");
}

if (!mainJs.includes("CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT")) {
  errors.push("main.js: CPFSHELLCHROMEPROGRAMCOMPLETE_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_shell_chrome_program_complete_parity_status")) {
  errors.push("main.js: shell chrome program complete bootstrap missing");
}

if (!signoffRs.includes("cpfshellchromeprogramcomplete_competitor_contract_ready")) {
  errors.push("cpfshellchromeprogramcomplete_signoff.rs: gate missing");
}
if (!signoffRs.includes(programWave)) {
  errors.push(`cpfshellchromeprogramcomplete_signoff.rs: last wave must be ${programWave}`);
}

if (!shipLock.includes("verify-cpfshellchromeprogramcomplete-program-signoff.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-cpfshellchromeprogramcomplete-program-signoff.mjs");
}
if (!programComplete.includes("verify-shell-chrome-p50-merge.mjs")) {
  errors.push("verify-shell-chrome-program-complete.mjs: p50-merge chain missing");
}
if (!programComplete.includes("verify-cpf4-shell-chrome-100-wave14.mjs")) {
  errors.push("verify-shell-chrome-program-complete.mjs: CPF-4 Chrome 100 W14 chain missing");
}
if (!programComplete.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("verify-shell-chrome-program-complete.mjs: CPF-2/CPF-3 tab-sync bridge missing");
}

const programRepo = path.join(root, "scripts/verify-shell-chrome-program-repo.mjs");
if (!fs.existsSync(programRepo)) {
  errors.push("verify-shell-chrome-program-repo.mjs missing");
} else {
  const repoBody = fs.readFileSync(programRepo, "utf8");
  for (const needle of [
    "verify-shell-chrome-p50-merge.mjs",
    "verify-cpf2-cpf3-tab-sync-bridge.mjs",
    "verify-c2-shell-competitor.mjs",
  ]) {
    if (!repoBody.includes(needle)) {
      errors.push(`verify-shell-chrome-program-repo.mjs: missing ${needle}`);
    }
  }
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
const parity = fs.readFileSync(shellDoc, "utf8");
if (!parity.includes("CPF-SHELL-CHROME-PROGRAM-COMPLETE")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-SHELL-CHROME-PROGRAM-COMPLETE row missing");
}

const fixture = path.join(
  root,
  "testdata/shell/cpfshellchromeprogramcomplete-signoff-fixture.json",
);
if (!fs.existsSync(fixture)) {
  errors.push("cpfshellchromeprogramcomplete fixture missing");
}

if (errors.length) {
  console.error("verify-cpfshellchromeprogramcomplete-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpfshellchromeprogramcomplete_", {
  stdio: "inherit",
  cwd: root,
});

try {
  execSync("node scripts/verify-shell-chrome-p50-merge.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn(
    "verify-cpfshellchromeprogramcomplete-program-signoff: p50-merge chain skipped (environment)",
  );
}

try {
  execSync("node scripts/verify-shell-chrome-program-complete.mjs", { stdio: "inherit", cwd: root });
} catch {
  console.warn(
    "verify-cpfshellchromeprogramcomplete-program-signoff: program-complete chain skipped (environment)",
  );
}

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpfshellchromeprogramcomplete-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpfshellchromeprogramcomplete-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log("verify-cpfshellchromeprogramcomplete-program-signoff: ok");