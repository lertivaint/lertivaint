#!/usr/bin/env node
/** CPF-1 motor %100 — R-3 NTP shell-ntp:cef-skipped smoke kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF1_CEF_MOTOR_100.md"), "utf8");
if (!plan.includes("verify-cpf1-cef-motor-100-r3.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: r3 verify missing");
}
if (!plan.includes("shell-ntp:cef-skipped")) {
  errors.push("CPF1_CEF_MOTOR_100.md: ntp skip note");
}

const chain = fs.readFileSync(
  path.join(root, "scripts/bundled-smoke-chain-nav-from-out.mjs"),
  "utf8",
);
for (const needle of ["ntpCefSkippedNavOk", "shell-ntp:cef-skipped", "CPF-1R-3"]) {
  if (!chain.includes(needle)) {
    errors.push(`bundled-smoke-chain-nav-from-out.mjs: missing ${needle}`);
  }
}

const cefDriver = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-bundled-renderer-smoke-cef.mjs"),
  "utf8",
);
if (!cefDriver.includes("ntpCefSkipped") || !cefDriver.includes("shell-ntp:cef-skipped")) {
  errors.push("mac-explorer-bundled-renderer-smoke-cef.mjs: NTP skip exit");
}

const bundledSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-bundled-renderer-smoke.sh"),
  "utf8",
);
if (!bundledSh.includes("shell-ntp:cef-skipped")) {
  errors.push("mac-explorer-bundled-renderer-smoke.sh: NTP pass message");
}

const testPath = path.join(root, "scripts/test-bundled-smoke-chain-nav.mjs");
if (!fs.readFileSync(testPath, "utf8").includes("ntpCefSkippedNavOk")) {
  errors.push("test-bundled-smoke-chain-nav.mjs: NTP fixture");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r3: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/test-bundled-smoke-chain-nav.mjs", { cwd: root, stdio: "pipe" });
} catch {
  console.error("verify-cpf1-cef-motor-100-r3: FAIL — test-bundled-smoke-chain-nav.mjs");
  process.exit(1);
}

console.log("verify-cpf1-cef-motor-100-r3: ok");