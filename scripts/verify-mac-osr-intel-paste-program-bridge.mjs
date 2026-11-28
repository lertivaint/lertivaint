#!/usr/bin/env node
/** P20 — Intel paste raporu × OSR üç katman program kaydı köprüsü. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-intel-paste-program-bridge-p20-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_OSR_INTEL_PASTE_PROGRAM_BRIDGE_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_INTEL_PASTE_PROGRAM_BRIDGE_CONTRACT");
}

const paste = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-paste-report.sh"),
  "utf8",
);
if (!paste.includes("verify-mac-osr-intel-paste-program-bridge.mjs")) {
  errors.push("intel-paste-report: repo verify hook");
}
if (!paste.includes("explorer-osr-three-layer-program-record-last.json")) {
  errors.push("intel-paste-report: P19 three-layer record");
}
if (!paste.includes("mac-osr-three-layer-program-signoff.ok")) {
  errors.push("intel-paste-report: P21 stamp");
}
if (!paste.includes(contract)) {
  errors.push("intel-paste-report: P20 contract banner");
}

const gate = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"),
  "utf8",
);
if (!gate.includes("verify-mac-osr-intel-paste-program-bridge.mjs")) {
  errors.push("intel-daily-ship-gate: P20 verify");
}

const recordVerify = fs.readFileSync(
  path.join(root, "scripts/verify-mac-osr-field-program-record.mjs"),
  "utf8",
);
if (!recordVerify.includes("intel-paste-report")) {
  errors.push("field-program-record verify: intel-paste bridge doc");
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/cpf-intel-field-program-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.mac_osr_intel_paste_program_bridge_contract !== contract) {
  errors.push("cpf-intel-field fixture: mac_osr_intel_paste_program_bridge_contract");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P20")) {
  errors.push("osr-three-layer-tab-sync.md: P20");
}

if (errors.length) {
  console.error("verify-mac-osr-intel-paste-program-bridge: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-intel-paste-program-bridge: ok (${contract})`);