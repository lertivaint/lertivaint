#!/usr/bin/env node
/** CPF-4R-0 — günlük sürücü golden akış kontratı + CPF-4 zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const dailyRs = fs.readFileSync(
  path.join(root, "crates/lertiva-shell/src/cpf4r0_daily.rs"),
  "utf8",
);

if (!lib.includes("SHELL_CPF4R0_DAILY_CONTRACT")) {
  errors.push("lib.rs: SHELL_CPF4R0_DAILY_CONTRACT missing");
}
if (!lib.includes('SHELL_CPF4R0_DAILY_CONTRACT: &str = "cpf4r0-daily-v1"')) {
  errors.push("lib.rs: SHELL_CPF4R0_DAILY_CONTRACT missing");
}
for (const needle of [
  "daily_driver_contract_ready",
  "daily_driver_mac_ready",
  "daily_driver_golden_flows",
  "cpf4r0_daily_contract",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: ShellChromeParityStatus missing ${needle}`);
  }
}

if (!mainJs.includes('CPF4R0_DAILY_CONTRACT = "cpf4r0-daily-v1"')) {
  errors.push("main.js: CPF4R0_DAILY_CONTRACT missing");
}
for (const needle of [
  "shell_chrome_parity_status",
  "dataset.cpf4r0DailyContract",
  "dataset.cpf4r0GoldenFlows",
  "dataset.cpf4r0MacDailyReady",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

for (const needle of [
  "cpf4r0_daily_driver_fixture",
  "cpf4r0_mac_smoke_stamp_valid",
  "cpf4r0_competitor_contract_ready",
  "download_shelf",
]) {
  if (!dailyRs.includes(needle)) {
    errors.push(`cpf4r0_daily.rs: missing ${needle}`);
  }
}

const fixture = path.join(root, "testdata/shell/cpf4r0-daily-driver-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/shell/cpf4r0-daily-driver-fixture.json missing");
}

const checklist = path.join(root, "docs/SHELL_DAILY_DRIVER_CHECKLIST.md");
if (!fs.existsSync(checklist)) {
  errors.push("docs/SHELL_DAILY_DRIVER_CHECKLIST.md missing");
} else if (!fs.readFileSync(checklist, "utf8").includes("CPF-4R-0")) {
  errors.push("SHELL_DAILY_DRIVER_CHECKLIST.md: CPF-4R-0 note missing");
}

const macSmoke = path.join(root, "scripts/mac-explorer-shell-daily-driver-smoke.sh");
const goldenEight = path.join(root, "scripts/verify-cpf4r0-golden-eight.mjs");
if (!fs.existsSync(goldenEight)) {
  errors.push("scripts/verify-cpf4r0-golden-eight.mjs missing");
}
if (!fs.existsSync(macSmoke)) {
  errors.push("scripts/mac-explorer-shell-daily-driver-smoke.sh missing");
}

const shellDoc = path.join(root, "docs/SHELL_COMPETITOR_PARITY.md");
if (!fs.readFileSync(shellDoc, "utf8").includes("CPF-4R-0")) {
  errors.push("SHELL_COMPETITOR_PARITY.md: CPF-4R-0 row missing");
}

if (errors.length) {
  console.error("verify-cpf4r0-shell-mac-daily: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf4r0_", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf4-shell-parity.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-cpf4r0-golden-eight.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-shell-progressive-nav-paint-v1.mjs", { stdio: "inherit", cwd: root });
execSync("node scripts/verify-shell-nav-pending-paint-s2-v1.mjs", { stdio: "inherit", cwd: root });
console.log("verify-cpf4r0-shell-mac-daily: ok");