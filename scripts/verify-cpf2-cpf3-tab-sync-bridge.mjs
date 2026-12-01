#!/usr/bin/env node
/** CPF-2 R-10 ↔ CPF-3 R-7 tab-sync köprü çapraz kapı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const cpf2 = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/cpf2_osr_signoff.rs"),
  "utf8",
);
const cpf3 = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/cpf3_fluidity_signoff.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);

for (const contract of ["cpf2-osr-multi-tab-lvos-v1", "cpf3-fluidity-tab-sync-v1"]) {
  if (!cpf2.includes(contract)) errors.push(`cpf2_osr_signoff.rs: ${contract}`);
  if (!cpf3.includes(contract)) errors.push(`cpf3_fluidity_signoff.rs: ${contract}`);
  if (!mainJs.includes(contract)) errors.push(`main.js: ${contract}`);
}

const fx2 = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-program-complete-fixture.json"), "utf8"),
);
const fx3 = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf3-fluidity-program-complete-fixture.json"), "utf8"),
);
if (fx2.cpf3_fluidity_tab_sync_bridge_contract !== "cpf3-fluidity-tab-sync-v1") {
  errors.push("cpf2 fixture: cpf3 bridge contract");
}
if (fx3.cpf2_osr_multi_tab_lvos_contract !== "cpf2-osr-multi-tab-lvos-v1") {
  errors.push("cpf3 fixture: cpf2 bridge contract");
}

const probe = fs.readFileSync(path.join(root, "scripts/mac-explorer-runtime-probe.sh"), "utf8");
const quick = fs.readFileSync(path.join(root, "scripts/mac-explorer-quick-strings.sh"), "utf8");
for (const [file, body] of [
  ["runtime-probe.sh", probe],
  ["quick-strings.sh", quick],
]) {
  for (const needle of ["cpf2-osr-multi-tab-lvos-v1", "cpf3-fluidity-tab-sync-v1"]) {
    if (!body.includes(needle)) errors.push(`${file}: ${needle}`);
  }
}
const runtimeProbeVerify = fs.readFileSync(
  path.join(root, "scripts/verify-mac-osr-runtime-probe.mjs"),
  "utf8",
);
if (!runtimeProbeVerify.includes("cpf2-osr-multi-tab-lvos-v1")) {
  errors.push("verify-mac-osr-runtime-probe.mjs: cpf2-osr-multi-tab-lvos-v1");
}
const p17 = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-tab-sync-program-complete.sh"),
  "utf8",
);
if (!p17.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("mac-explorer-osr-tab-sync-program-complete.sh: bridge verify");
}

const p22 = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-holistic-program-complete.sh"),
  "utf8",
);
if (!p22.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("mac-explorer-osr-holistic-program-complete.sh: bridge verify");
}

const shellProgram = fs.readFileSync(
  path.join(root, "scripts/verify-shell-chrome-program-complete.mjs"),
  "utf8",
);
if (!shellProgram.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("verify-shell-chrome-program-complete.mjs: bridge verify");
}

const p10 = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-daily-driver-program-complete.sh"),
  "utf8",
);
if (!p10.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("mac-explorer-osr-daily-driver-program-complete.sh: bridge verify");
}

const shipLock = fs.readFileSync(path.join(root, "scripts/cpf0-ship-lock-verify.sh"), "utf8");
if (!shipLock.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: bridge verify");
}

const strictGate = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-strict-three-layer-gate.sh"),
  "utf8",
);
if (!strictGate.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("mac-explorer-osr-strict-three-layer-gate.sh: bridge verify");
}

if (errors.length) {
  console.error("verify-cpf2-cpf3-tab-sync-bridge: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf2-cpf3-tab-sync-bridge: ok");