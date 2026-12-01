#!/usr/bin/env node
/** CPF-1 motor %100 — R-6 bellek / helper bütçesi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF1_CEF_MOTOR_100.md"), "utf8");
if (!plan.includes("verify-cpf1-cef-motor-100-r6.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: r6 verify missing");
}
if (!plan.includes("cef-motor-memory-soak-smoke.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: memory soak script");
}

const fixturePath = path.join(root, "testdata/cef/cpf1-motor-memory-soak-fixture.json");
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== "cpf1-motor-memory-soak-v1") {
  errors.push("cpf1-motor-memory-soak-fixture.json: contract");
}

for (const rel of [
  "scripts/cef-motor-memory-soak-smoke.mjs",
  "scripts/mac-explorer-cef-motor-memory-soak-smoke.sh",
  "scripts/mac-explorer-reset-shell-state.sh",
  "scripts/mac-explorer-golden-url-smoke.sh",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const chain = fs.readFileSync(
  path.join(root, "scripts/bundled-smoke-chain-nav-from-out.mjs"),
  "utf8",
);
for (const needle of [
  "cpf1MotorHelperBudgetOk",
  "smokeHelperCountsFromText",
  "CPF-1R-6",
]) {
  if (!chain.includes(needle)) {
    errors.push(`bundled-smoke-chain-nav-from-out.mjs: missing ${needle}`);
  }
}

const cefDriver = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-bundled-renderer-smoke-cef.mjs"),
  "utf8",
);
if (!cefDriver.includes("helper_count")) {
  errors.push("bundled-renderer-smoke-cef.mjs: SMOKE_META helper_count");
}

const soakSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cef-motor-memory-soak-smoke.sh"),
  "utf8",
);
if (!soakSh.includes("cpf1-motor-memory-soak-v1")) {
  errors.push("memory soak smoke: contract stamp");
}
if (!soakSh.includes("mac-explorer-reset-shell-state.sh")) {
  errors.push("memory soak smoke: zombie runbook");
}

const libRs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (
  !libRs.includes("cpf1-motor-close-tab-lvos-purge-v1") ||
  !libRs.includes("remove_lvos_for_tab")
) {
  errors.push("explorer-desktop: close_tab LVOS purge (CPF-1R-6)");
}
const osrShm = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/osr_shm.rs"),
  "utf8",
);
if (!osrShm.includes("pub fn remove_lvos_for_tab")) {
  errors.push("lertiva-core: remove_lvos_for_tab");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("mac-explorer-cef-motor-memory-soak-smoke.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: R-6 memory soak");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r6: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/cef-motor-memory-soak-smoke.mjs", { cwd: root, stdio: "pipe" });
} catch (e) {
  console.error("verify-cpf1-cef-motor-100-r6: FAIL — cef-motor-memory-soak-smoke.mjs");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf1-cef-motor-100-r6: ok");