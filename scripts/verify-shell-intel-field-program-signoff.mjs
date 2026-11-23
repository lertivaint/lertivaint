#!/usr/bin/env node
/** Shell Intel saha program kapanışı — CPF Intel + kabuk program stack (C2→B2). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "shell-intel-field-program-signoff-v1";
const errors = [];

for (const rel of [
  "testdata/shell/shell-intel-field-program-signoff-fixture.json",
  "scripts/mac-explorer-shell-intel-field-program-signoff-smoke.sh",
  "scripts/verify-cpf-intel-field-program-signoff.mjs",
  "scripts/verify-cpfshellb2programkapanis-program-signoff.mjs",
  "crates/lertiva-shell/src/shell_intel_field_program_signoff.rs",
  "docs/SHELL_COMPETITOR_PARITY.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);

if (!lib.includes("shell_intel_field_program_parity_status")) {
  errors.push("lib.rs: shell_intel_field_program_parity_status missing");
}
if (!lib.includes(contract)) {
  errors.push(`lib.rs: ${contract} missing`);
}
for (const field of [
  "shell_intel_field_program_ready",
  "cpf_intel_field_program_ready",
  "cpf_shell_b2_program_kapanis_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellIntelFieldProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes(`SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT = "${contract}"`)) {
  errors.push("main.js: SHELL_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_intel_field_program_parity_status")) {
  errors.push("main.js: shell intel field program bootstrap missing");
}
if (!mainJs.includes("dataset.shellIntelFieldProgramReady")) {
  errors.push("main.js: shellIntelFieldProgramReady marker missing");
}

for (const needle of [
  "pushShellIntelFieldProgramLines",
  "shell-intel-field-technical",
  "shellIntelFieldProgramDailyLine",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/shell-intel-field-program-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}
if (fixture.depends_on !== "cpf-intel-field-program-signoff-v1") {
  errors.push("fixture depends_on cpf intel field program");
}
if (fixture.terminal_shell_contract !== "cpfshellb2programkapanis-signoff-v1") {
  errors.push("fixture terminal_shell_contract cpfshellb2");
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-shell-intel-field-program-signoff-smoke.sh"),
  "utf8",
);
if (!smoke.includes("verify-shell-intel-field-program-signoff.mjs")) {
  errors.push("shell intel program smoke: missing verify-shell-intel-field-program-signoff.mjs");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-shell-intel-field-program-signoff.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: shell intel field program verify");
}
if (!ops.includes("shell_intel_field_program_parity_status")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: shell_intel_field_program_parity_status");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("shell_intel_field_program_parity_status")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: shell intel field program row missing");
}

const e2e = path.join(root, "e2e/shell-intel-field-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("shell-intel-field-program-signoff e2e missing");
}

if (errors.length) {
  console.error("verify-shell-intel-field-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf-intel-field-program-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});

const shellStack = [
  "verify-cpfc2program-program-signoff.mjs",
  "verify-cpfshellchromeprogram-program-signoff.mjs",
  "verify-cpfshellprogramkapanis-program-signoff.mjs",
  "verify-cpfshellchromeprogramcomplete-program-signoff.mjs",
  "verify-cpfshellrealcompetitorprogram-program-signoff.mjs",
  "verify-real-competitor-ux.mjs",
  "verify-c2-shell-competitor.mjs",
  "verify-cpfshellc2programkapanis-program-signoff.mjs",
  "verify-b2-shell-e2e.mjs",
  "verify-cpfshellb2programkapanis-program-signoff.mjs",
];

for (const script of shellStack) {
  execSync(`node scripts/${script}`, { cwd: root, stdio: "inherit" });
}

execSync("cargo test -p lertiva-shell shell_intel_field_program_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-shell-intel-field-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/shell-intel-field-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log(`verify-shell-intel-field-program-signoff: ok (${contract})`);