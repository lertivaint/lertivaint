#!/usr/bin/env node
/** CPF-10 Intel dağıtım saha — CPF-9 sonrası repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf10-intel-field-signoff-v1";
const errors = [];

for (const rel of [
  "testdata/shell/cpf10-intel-field-signoff-fixture.json",
  "scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh",
  "scripts/verify-cpf9-intel-field-signoff.mjs",
  "scripts/verify-cpf10-intel-field-chain.mjs",
  "docs/DISTRIBUTION_COMPETITOR_PARITY.md",
  "docs/DISTRIBUTION_PRODUCTION.md",
  "crates/lertiva-shell/src/cpf10_intel_field_signoff.rs",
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

if (!lib.includes("shell_cpf10_intel_field_signoff_parity_status")) {
  errors.push("lib.rs: shell_cpf10_intel_field_signoff_parity_status missing");
}
if (!lib.includes(contract)) {
  errors.push(`lib.rs: ${contract} missing`);
}
for (const field of [
  "cpf10_intel_field_signoff_ready",
  "cpf9_intel_field_signoff_ready",
  "distribution_field_signoff_ready",
  "cpf10r7_program_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpf10IntelFieldSignoffParityStatus missing ${field}`);
  }
}

if (!mainJs.includes(`CPF10_INTEL_FIELD_SIGNOFF_CONTRACT = "${contract}"`)) {
  errors.push("main.js: CPF10_INTEL_FIELD_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf10_intel_field_signoff_parity_status")) {
  errors.push("main.js: cpf10 intel field bootstrap missing");
}
if (!mainJs.includes("dataset.cpf10IntelFieldSignoffReady")) {
  errors.push("main.js: cpf10IntelFieldSignoffReady marker missing");
}

for (const needle of [
  "pushCpf10IntelFieldSignoffLines",
  "cpf10-intel-field-technical",
  "cpf10IntelFieldSignoffDailyLine",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/cpf10-intel-field-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}
if (fixture.depends_on !== "cpf9-intel-field-signoff-v1") {
  errors.push("fixture depends_on cpf9 intel field");
}
if (fixture.distribution_contract !== "cpf10-distribution-v1") {
  errors.push("fixture distribution_contract");
}
if (fixture.program_signoff_contract !== "cpf10r7-signoff-v1") {
  errors.push("fixture program_signoff_contract cpf10r7");
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh"),
  "utf8",
);
if (!smoke.includes("verify-cpf10-intel-field-signoff.mjs")) {
  errors.push("cpf10 intel smoke: missing verify-cpf10-intel-field-signoff.mjs");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-cpf10-intel-field-signoff.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf10 intel field verify");
}
if (!ops.includes("shell_cpf10_intel_field_signoff_parity_status")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: shell_cpf10_intel_field_signoff_parity_status");
}
if (!ops.includes("cpf10-intel-field-chain-v1")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf10-intel-field-chain-v1");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("shell_cpf10_intel_field_signoff_parity_status")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: cpf10 intel field row missing");
}

const e2e = path.join(root, "e2e/cpf10-intel-field-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf10-intel-field-signoff e2e missing");
}

if (errors.length) {
  console.error("verify-cpf10-intel-field-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf9-intel-field-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf10-distribution.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf10r7-program-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf10-intel-field-chain.mjs", {
  cwd: root,
  stdio: "inherit",
});

execSync("cargo test -p lertiva-shell cpf10_intel_field --quiet", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf10-intel-field-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf10-intel-field-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log(`verify-cpf10-intel-field-signoff: ok (${contract})`);