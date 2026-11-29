#!/usr/bin/env node
/** CPF-4 ürün + CPF-5…12 tüketici Ayarlar yüzeyi — program kapanışı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";
import { verifyExplorerShellFixWaveInLib } from "./lib/explorer-shell-fix-wave.mjs";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf-consumer-surface-program-v1";
const programWave = "0.0.128-cpfshellb2programkapanis-program-signoff";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
verifyExplorerShellFixWaveInLib(lib, errors);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const signoffRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf_consumer_surface_program.rs"),
  "utf8",
);

if (
  !lib.includes("SHELL_CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT") ||
  !lib.includes(contract)
) {
  errors.push("lib.rs: SHELL_CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT missing");
}
if (!lib.includes("shell_cpf_consumer_surface_parity_status")) {
  errors.push("lib.rs: shell_cpf_consumer_surface_parity_status missing");
}
for (const field of [
  "consumer_surface_program_ready",
  "consumer_shell_chrome_ready",
  "consumer_boot_markers_ready",
  "consumer_r1_chain_ready",
]) {
  if (!lib.includes(field)) {
    errors.push(`lib.rs: ShellCpfConsumerSurfaceParityStatus missing ${field}`);
  }
}

if (!mainJs.includes(`CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT = "${contract}"`)) {
  errors.push("main.js: CPF_CONSUMER_SURFACE_PROGRAM_CONTRACT missing");
}
if (!mainJs.includes("shell_cpf_consumer_surface_parity_status")) {
  errors.push("main.js: consumer surface bootstrap missing");
}
if (!mainJs.includes("markCpfConsumerSurfaceBootReady")) {
  errors.push("main.js: markCpfConsumerSurfaceBootReady missing");
}
if (!mainJs.includes("dataset.cpfConsumerSurfaceProgramReady")) {
  errors.push("main.js: cpfConsumerSurfaceProgramReady marker missing");
}
if (!mainJs.includes("cpf-consumer-surface-boot-v1")) {
  errors.push("main.js: cpf-consumer-surface-boot-v1 missing");
}

for (const needle of [
  "pushCpfConsumerSurfaceProgramLines",
  "cpfConsumerSurfaceDailyLine",
  "consumer-surface-technical",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

for (const surface of [
  "cpf5-sandbox-consumer-surface-v1",
  "cpf12-mobile-consumer-surface-v1",
  "cpf4-product-consumer-shell-v1",
]) {
  if (!shellChrome.includes(surface)) {
    errors.push(`shell-chrome.js: missing consumer surface ${surface}`);
  }
}

if (!signoffRs.includes("cpf_consumer_surface_program_ready")) {
  errors.push("cpf_consumer_surface_program.rs: gate missing");
}
if (!signoffRs.includes(programWave)) {
  errors.push(`cpf_consumer_surface_program.rs: wave must be ${programWave}`);
}

const r1Scripts = [
  "verify-cpf5-sandbox-r1-macos-ui.mjs",
  "verify-cpf6-web-compat-r1-macos-ui.mjs",
  "verify-cpf7-extensions-r1-macos-ui.mjs",
  "verify-cpf8-devtools-r1-macos-ui.mjs",
  "verify-cpf9-sync-r1-macos-ui.mjs",
  "verify-cpf10-distribution-r1-macos-ui.mjs",
  "verify-cpf11-lertiva-r1-macos-ui.mjs",
  "verify-cpf12-mobile-r1-macos-ui.mjs",
];
for (const script of r1Scripts) {
  if (!signoffRs.includes(script)) {
    errors.push(`cpf_consumer_surface_program.rs: must reference ${script}`);
  }
  if (!fs.existsSync(path.join(root, "scripts", script))) {
    errors.push(`missing scripts/${script}`);
  }
}

const fixture = path.join(root, "testdata/shell/cpf-consumer-surface-program-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("cpf-consumer-surface-program fixture missing");
} else {
  const f = JSON.parse(fs.readFileSync(fixture, "utf8"));
  if (f.contract !== contract) {
    errors.push(`fixture contract expected ${contract}`);
  }
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (
  !fs.existsSync(ops) ||
  !fs.readFileSync(ops, "utf8").includes("verify-cpf-consumer-surface-program.mjs")
) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: consumer surface program verify missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (
  !fs.existsSync(shellDoc) ||
  !fs.readFileSync(shellDoc, "utf8").includes("shell_cpf_consumer_surface_parity_status")
) {
  errors.push("SHELL_COMPETITOR_PARITY.md: consumer surface row missing");
}

const verifyCpf4r5 = fs.readFileSync(path.join(root, "scripts/verify-cpf4r5-ui.mjs"), "utf8");
if (!verifyCpf4r5.includes("cpf-consumer-surface-boot-v1")) {
  errors.push("verify-cpf4r5-ui.mjs: consumer boot marker missing");
}

if (errors.length) {
  console.error("verify-cpf-consumer-surface-program: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf_consumer_surface_ --quiet", {
  stdio: "inherit",
  cwd: root,
});

let runPlaywright = false;
try {
  execSync("bash scripts/playwright-smoke-available.sh", { stdio: "pipe", cwd: root });
  runPlaywright = fs.existsSync(path.join(root, "playwright.config.mjs"));
} catch {
  console.warn("verify-cpf-consumer-surface-program: Playwright atlandı");
}
if (runPlaywright) {
  if (process.env.CI) {
    execSync("npx playwright install chromium", { stdio: "inherit", cwd: root });
  }
  execSync(
    "npx playwright test e2e/cpf-consumer-surface-program.spec.mjs --config playwright.config.mjs",
    { stdio: "inherit", cwd: root, env: { ...process.env, CI: process.env.CI || "1" } },
  );
}

console.log(`verify-cpf-consumer-surface-program: ok (${contract})`);