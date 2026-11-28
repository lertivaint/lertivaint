#!/usr/bin/env node
/** P8 — Mac OSR günlük sürücü × Intel field program zinciri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-intel-field-bridge-p8-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_INTEL_FIELD_BRIDGE_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_INTEL_FIELD_BRIDGE_CONTRACT");
}

const gate = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"),
  "utf8",
);
if (!gate.includes("verify-mac-osr-intel-field-bridge.mjs")) {
  errors.push("intel-daily-ship-gate: verify-mac-osr-intel-field-bridge.mjs");
}

const chain = fs.readFileSync(
  path.join(root, "scripts/verify-cpf-intel-field-program-chain.mjs"),
  "utf8",
);
for (const needle of [
  "verify-mac-osr-program-signoff.mjs",
  "mac-osr-intel-field-bridge-p8-v1",
]) {
  if (!chain.includes(needle)) {
    errors.push(`verify-cpf-intel-field-program-chain: missing ${needle}`);
  }
}

const intelSmoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf-intel-field-program-signoff-smoke.sh"),
  "utf8",
);
if (!intelSmoke.includes("verify-mac-osr-intel-field-bridge.mjs")) {
  errors.push("cpf-intel-field-program-smoke: mac osr intel bridge verify");
}

const fixturePath = path.join(
  root,
  "testdata/shell/cpf-intel-field-program-signoff-fixture.json",
);
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.mac_osr_program_signoff_contract !== "mac-osr-program-signoff-v1") {
  errors.push("cpf-intel-field-program fixture: mac_osr_program_signoff_contract");
}
if (fixture.mac_osr_intel_field_bridge_contract !== contract) {
  errors.push("cpf-intel-field-program fixture: mac_osr_intel_field_bridge_contract");
}
if (fixture.mac_osr_tab_sync_program_complete_contract !== "mac-osr-tab-sync-program-complete-p17-v1") {
  errors.push("cpf-intel-field-program fixture: mac_osr_tab_sync_program_complete_contract");
}
if (fixture.mac_osr_three_layer_program_signoff_contract !== "mac-osr-three-layer-program-signoff-p18-v1") {
  errors.push("cpf-intel-field-program fixture: mac_osr_three_layer_program_signoff_contract");
}
if (fixture.mac_osr_field_program_record_contract !== "mac-osr-field-program-record-p19-v1") {
  errors.push("cpf-intel-field-program fixture: mac_osr_field_program_record_contract");
}
if (fixture.mac_osr_intel_paste_program_bridge_contract !== "mac-osr-intel-paste-program-bridge-p20-v1") {
  errors.push("cpf-intel-field-program fixture: mac_osr_intel_paste_program_bridge_contract");
}
if (fixture.mac_osr_program_signoff_chain_contract !== "mac-osr-program-signoff-chain-p21-v1") {
  errors.push("cpf-intel-field-program fixture: mac_osr_program_signoff_chain_contract");
}
if (fixture.mac_osr_holistic_program_complete_contract !== "mac-osr-holistic-program-complete-p22-v1") {
  errors.push("cpf-intel-field-program fixture: mac_osr_holistic_program_complete_contract");
}
const gatePaste = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"),
  "utf8",
);
if (!gatePaste.includes("verify-mac-osr-intel-paste-program-bridge.mjs")) {
  errors.push("intel-daily-ship-gate: intel paste program bridge");
}

if (errors.length) {
  console.error("verify-mac-osr-intel-field-bridge: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-intel-field-bridge: ok (${contract})`);