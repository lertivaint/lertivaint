#!/usr/bin/env node
/** CPF-8 Intel DevTools saha — CPF-7 Intel sonrası repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-intel-field-signoff-v1";
const errors = [];

for (const rel of [
  "testdata/shell/cpf8-intel-field-signoff-fixture.json",
  "scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh",
  "scripts/verify-cpf7-intel-field-signoff.mjs",
  "scripts/verify-cpf8-intel-field-chain.mjs",
  "scripts/mac-explorer-cpf8-devtools-field-100-signoff.sh",
  "docs/CPF8_DEVTOOLS_100.md",
  "crates/lertiva-shell/src/cpf8_intel_field_signoff.rs",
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

if (!lib.includes("shell_cpf8_intel_field_signoff_parity_status")) {
  errors.push("lib.rs: shell_cpf8_intel_field_signoff_parity_status missing");
}
if (!lib.includes(contract)) {
  errors.push(`lib.rs: ${contract} missing`);
}
for (const field of [
  "cpf8_intel_field_signoff_ready",
  "cpf7_intel_field_signoff_ready",
  "devtools_field_signoff_ready",
  "cpf8r7_program_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf8IntelFieldSignoffParityStatus missing ${field}`);
  }
}

if (!mainJs.includes(`CPF8_INTEL_FIELD_SIGNOFF_CONTRACT = "${contract}"`)) {
  errors.push("main.js: CPF8_INTEL_FIELD_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf8_intel_field_signoff_parity_status")) {
  errors.push("main.js: cpf8 intel field bootstrap missing");
}
if (!mainJs.includes("dataset.cpf8IntelFieldSignoffReady")) {
  errors.push("main.js: cpf8IntelFieldSignoffReady marker missing");
}

for (const needle of [
  "pushCpf8IntelFieldSignoffLines",
  "cpf8-intel-field-technical",
  "cpf8IntelFieldSignoffDailyLine",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/cpf8-intel-field-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}
if (fixture.depends_on !== "cpf7-intel-field-signoff-v1") {
  errors.push("fixture depends_on cpf7 intel field");
}
if (fixture.devtools_contract !== "cpf8-devtools-v1") {
  errors.push("fixture devtools_contract");
}
if (fixture.program_signoff_contract !== "cpf8-devtools-r6-program-v1") {
  errors.push("fixture program_signoff_contract cpf8 devtools r6");
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh"),
  "utf8",
);
if (!smoke.includes("verify-cpf8-intel-field-signoff.mjs")) {
  errors.push("cpf8 intel smoke: missing verify-cpf8-intel-field-signoff.mjs");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-cpf8-intel-field-signoff.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf8 intel field verify");
}
if (!ops.includes("shell_cpf8_intel_field_signoff_parity_status")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: shell_cpf8_intel_field_signoff_parity_status");
}
if (!ops.includes("cpf8-intel-field-chain-v1")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf8-intel-field-chain-v1");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("shell_cpf8_intel_field_signoff_parity_status")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: cpf8 intel field row missing");
}

const e2e = path.join(root, "e2e/cpf8-intel-field-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf8-intel-field-signoff e2e missing");
}

if (errors.length) {
  console.error("verify-cpf8-intel-field-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf7-intel-field-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf8-devtools.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf8r7-program-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf8-intel-field-chain.mjs", {
  cwd: root,
  stdio: "inherit",
});

execSync("cargo test -p lertiva-shell cpf8_intel_field --quiet", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf8-intel-field-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf8-intel-field-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log(`verify-cpf8-intel-field-signoff: ok (${contract})`);