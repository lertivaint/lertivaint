#!/usr/bin/env node
/** CPF-1 motor %100 — R-2 soğuk açılış / cold boot bundled smoke kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = path.join(root, "docs/CPF1_CEF_MOTOR_100.md");
const planBody = fs.readFileSync(plan, "utf8");
if (!planBody.includes("verify-cpf1-cef-motor-100-r2.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: r2 verify missing");
}
if (!planBody.includes("mac-explorer-cold-boot-bundled-smoke.sh")) {
  errors.push("CPF1_CEF_MOTOR_100.md: cold-boot script missing");
}

for (const rel of [
  "scripts/mac-explorer-cold-boot-bundled-smoke.sh",
  "scripts/mac-explorer-launch-trace.sh",
  "scripts/mac-explorer-bundled-renderer-smoke.sh",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const cold = fs.readFileSync(path.join(root, "scripts/mac-explorer-cold-boot-bundled-smoke.sh"), "utf8");
if (!cold.includes("cpf1-motor-cold-boot-v1")) {
  errors.push("cold-boot script: contract stamp");
}
if (!cold.includes("LERTIVAINT_CEF_USER_DATA")) {
  errors.push("cold-boot script: fresh CEF profile per try");
}

const host = fs.readFileSync(path.join(root, "crates/lertiva-bridge/src/host.rs"), "utf8");
if (!host.includes("CEF_COLD_NAV_ATTEMPTS")) {
  errors.push("lertiva-bridge: CEF_COLD_NAV_ATTEMPTS");
}

const libRs = fs.readFileSync(path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"), "utf8");
if (!libRs.includes("clear_persisted_osr_on_cef_boot")) {
  errors.push("explorer-desktop: clear_persisted_osr_on_cef_boot");
}
if (!libRs.includes("cef-user-data-recover")) {
  errors.push("explorer-desktop: cef-user-data-recover (CPF-0)");
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("bootstrapShellChromeMinimal")) {
  errors.push("main.js: bootstrapShellChromeMinimal");
}
if (!mainJs.includes("cpf1-motor-early-cef-promote-v1")) {
  errors.push("main.js: cpf1-motor-early-cef-promote-v1");
}
if (!mainJs.includes("cpf1-motor-early-cef-prewarm-v1")) {
  errors.push("main.js: cpf1-motor-early-cef-prewarm-v1");
}
if (!mainJs.includes("shell-progressive-nav-paint-v1")) {
  errors.push("main.js: shell-progressive-nav-paint-v1 (S1 progressive nav)");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("mac-explorer-cold-boot-bundled-smoke.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cold-boot script");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r2: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/test-bundled-smoke-chain-nav.mjs", { cwd: root, stdio: "pipe" });
} catch {
  errors.push("test-bundled-smoke-chain-nav.mjs failed");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r2: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf1-cef-motor-100-r2: ok");