#!/usr/bin/env node
/** CPF Intel saha program kapanışı — tüketici yüzey + CPF-12 Intel + PROGRAM-R-7. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf-intel-field-program-signoff-v1";
const consumerContract = "cpf-consumer-surface-program-v1";
const errors = [];

for (const rel of [
  "testdata/shell/cpf-intel-field-program-signoff-fixture.json",
  "scripts/mac-explorer-cpf-intel-field-program-signoff-smoke.sh",
  "scripts/verify-cpf12-intel-field-signoff.mjs",
  "scripts/verify-cpf-consumer-surface-program.mjs",
  "crates/lertiva-shell/src/cpf_intel_field_program_signoff.rs",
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

if (!lib.includes("shell_cpf_intel_field_program_parity_status")) {
  errors.push("lib.rs: shell_cpf_intel_field_program_parity_status missing");
}
if (!lib.includes(contract)) {
  errors.push(`lib.rs: ${contract} missing`);
}
for (const field of ["cpf_intel_field_program_ready", "consumer_surface_program_ready"]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpfIntelFieldProgramParityStatus missing ${field}`);
  }
}

if (!mainJs.includes(`CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT = "${contract}"`)) {
  errors.push("main.js: CPF_INTEL_FIELD_PROGRAM_SIGNOFF_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_intel_field_program_parity_status")) {
  errors.push("main.js: intel field program bootstrap missing");
}
if (!mainJs.includes("dataset.cpfIntelFieldProgramReady")) {
  errors.push("main.js: cpfIntelFieldProgramReady marker missing");
}

for (const needle of [
  "pushCpfIntelFieldProgramLines",
  "intel-field-technical",
  "cpfIntelFieldProgramDailyLine",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/cpf-intel-field-program-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}
if (fixture.depends_on !== "cpf12-intel-field-signoff-v1") {
  errors.push("fixture depends_on cpf12 intel field");
}
if (fixture.consumer_surface_contract !== consumerContract) {
  errors.push(`fixture consumer_surface_contract expected ${consumerContract}`);
}
if (fixture.mac_osr_program_signoff_contract !== "mac-osr-program-signoff-v1") {
  errors.push("fixture mac_osr_program_signoff_contract");
}
if (fixture.mac_osr_intel_field_bridge_contract !== "mac-osr-intel-field-bridge-p8-v1") {
  errors.push("fixture mac_osr_intel_field_bridge_contract");
}
if (fixture.mac_osr_tab_sync_program_complete_contract !== "mac-osr-tab-sync-program-complete-p17-v1") {
  errors.push("fixture mac_osr_tab_sync_program_complete_contract");
}
if (fixture.mac_osr_three_layer_program_signoff_contract !== "mac-osr-three-layer-program-signoff-p18-v1") {
  errors.push("fixture mac_osr_three_layer_program_signoff_contract");
}
if (fixture.mac_osr_field_program_record_contract !== "mac-osr-field-program-record-p19-v1") {
  errors.push("fixture mac_osr_field_program_record_contract");
}
if (fixture.mac_osr_intel_paste_program_bridge_contract !== "mac-osr-intel-paste-program-bridge-p20-v1") {
  errors.push("fixture mac_osr_intel_paste_program_bridge_contract");
}
if (fixture.mac_osr_program_signoff_chain_contract !== "mac-osr-program-signoff-chain-p21-v1") {
  errors.push("fixture mac_osr_program_signoff_chain_contract");
}
if (fixture.mac_osr_holistic_program_complete_contract !== "mac-osr-holistic-program-complete-p22-v1") {
  errors.push("fixture mac_osr_holistic_program_complete_contract");
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf-intel-field-program-signoff-smoke.sh"),
  "utf8",
);
if (!smoke.includes("verify-cpf-intel-field-program-signoff.mjs")) {
  errors.push("intel program smoke: missing verify-cpf-intel-field-program-signoff.mjs");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-cpf-intel-field-program-signoff.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf intel field program verify");
}
if (!ops.includes("shell_cpf_intel_field_program_parity_status")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: shell_cpf_intel_field_program_parity_status");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (
  !fs.readFileSync(shellDoc, "utf8").includes("shell_cpf_intel_field_program_parity_status")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: intel field program row missing");
}

const e2e = path.join(root, "e2e/cpf-intel-field-program-signoff.spec.mjs");
if (!fs.existsSync(e2e)) {
  errors.push("cpf-intel-field-program-signoff e2e missing");
}

if (errors.length) {
  console.error("verify-cpf-intel-field-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf-consumer-surface-program.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf12-intel-field-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpfprogramr7-program-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});

execSync("cargo test -p lertiva-shell cpf_intel_field_program_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf-intel-field-program-signoff: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf-intel-field-program-signoff.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log(`verify-cpf-intel-field-program-signoff: ok (${contract})`);