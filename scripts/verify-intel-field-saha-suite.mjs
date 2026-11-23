#!/usr/bin/env node
/** Intel saha suite — repo kapısı (Shell Intel zincir + suite script). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "intel-field-saha-suite-v1";
const errors = [];

for (const rel of [
  "testdata/shell/intel-field-saha-suite-fixture.json",
  "scripts/mac-explorer-intel-field-saha-suite.sh",
  ".github/workflows/intel-field-saha-suite.yml",
  "crates/lertiva-shell/src/intel_field_saha_suite.rs",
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
const suiteSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-field-saha-suite.sh"),
  "utf8",
);

if (!lib.includes("shell_intel_field_saha_suite_parity_status")) {
  errors.push("lib.rs: shell_intel_field_saha_suite_parity_status missing");
}
if (!lib.includes(contract)) {
  errors.push(`lib.rs: ${contract} missing`);
}

if (!mainJs.includes(`INTEL_FIELD_SAHA_SUITE_CONTRACT = "${contract}"`)) {
  errors.push("main.js: INTEL_FIELD_SAHA_SUITE_CONTRACT missing");
}
if (!mainJs.includes("shell_intel_field_saha_suite_parity_status")) {
  errors.push("main.js: saha suite bootstrap missing");
}
if (!mainJs.includes("dataset.intelFieldSahaSuiteReady")) {
  errors.push("main.js: intelFieldSahaSuiteReady marker missing");
}

for (const needle of [
  "pushIntelFieldSahaSuiteLines",
  "intel-field-saha-technical",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const needle of [
  "verify-shell-intel-field-program-chain.mjs",
  "verify-cpf-intel-field-program-chain.mjs",
  "intel-field-saha-suite-last.json",
  "--fast",
  "--full",
  "--mac",
]) {
  if (!suiteSh.includes(needle)) {
    errors.push(`mac-explorer-intel-field-saha-suite.sh: missing ${needle}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/shell/intel-field-saha-suite-fixture.json"), "utf8"),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}
if (fixture.depends_on !== "shell-intel-field-program-chain-v1") {
  errors.push("fixture depends_on shell-intel-field-program-chain-v1");
}
if (!fixture.modes?.includes("fast") || !fixture.modes?.includes("full")) {
  errors.push("fixture modes must include fast and full");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-intel-field-saha-suite.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: verify-intel-field-saha-suite.mjs");
}
if (!ops.includes("shell_intel_field_saha_suite_parity_status")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: shell_intel_field_saha_suite_parity_status");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("shell_intel_field_saha_suite_parity_status")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: saha suite row missing");
}

const e2e = path.join(root, "e2e/intel-field-saha-suite.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("intel-field-saha-suite e2e missing");
}

if (errors.length) {
  console.error("verify-intel-field-saha-suite: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf-intel-field-program-chain.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-shell-intel-field-program-chain.mjs", {
  cwd: root,
  stdio: "inherit",
});

execSync("cargo test -p lertiva-shell intel_field_saha_suite --quiet", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-intel-field-saha-suite: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/intel-field-saha-suite.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log(`verify-intel-field-saha-suite: ok (${contract})`);