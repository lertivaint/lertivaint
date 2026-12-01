#!/usr/bin/env node
/** P18 — OSR üç katman holistik program sign-off (P10 + P17). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-three-layer-program-signoff-p18-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_OSR_THREE_LAYER_PROGRAM_SIGNOFF_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_THREE_LAYER_PROGRAM_SIGNOFF_CONTRACT");
}

const signoffSh = path.join(
  root,
  "scripts/mac-explorer-osr-three-layer-program-signoff.sh",
);
if (!fs.existsSync(signoffSh)) {
  errors.push("mac-explorer-osr-three-layer-program-signoff.sh missing");
} else {
  const sh = fs.readFileSync(signoffSh, "utf8");
  if (!sh.includes(contract)) {
    errors.push("three-layer-program-signoff.sh: contract");
  }
  for (const needle of [
    "verify-mac-osr-three-layer-program-signoff.mjs",
    "mac-explorer-osr-daily-driver-program-complete.sh",
    "mac-explorer-osr-field-program-record.sh",
    "--mac-field",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`three-layer-program-signoff.sh: missing ${needle}`);
    }
  }
}

const dailyVerify = path.join(
  root,
  "scripts/verify-mac-osr-daily-driver-program-complete.mjs",
);
const dailyBody = fs.readFileSync(dailyVerify, "utf8");
if (!dailyBody.includes("mac-osr-three-layer-program-signoff-p18-v1")) {
  errors.push("verify-mac-osr-daily-driver-program-complete: P18 contract hook");
}
if (!dailyBody.includes("verify-mac-osr-tab-sync-program-complete.mjs")) {
  errors.push("verify-mac-osr-daily-driver-program-complete: P17 chain");
}

const inputDiag = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-input-diagnose.sh"),
  "utf8",
);
if (!inputDiag.includes("verify-mac-osr-three-layer-program-signoff.mjs")) {
  errors.push("osr-input-diagnose: P18 verify reference");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P18")) {
  errors.push("osr-three-layer-tab-sync.md: P18 section");
}
if (!doc.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("osr-three-layer-tab-sync.md: CPF-2/CPF-3 tab-sync bridge");
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (!fs.readFileSync(ops, "utf8").includes("mac-explorer-osr-three-layer-program-signoff")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: P18 operator script");
}

const fixturePath = path.join(
  root,
  "testdata/shell/cpf-intel-field-program-signoff-fixture.json",
);
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.mac_osr_tab_sync_program_complete_contract !== "mac-osr-tab-sync-program-complete-p17-v1") {
  errors.push("cpf-intel-field fixture: mac_osr_tab_sync_program_complete_contract");
}
if (fixture.mac_osr_three_layer_program_signoff_contract !== contract) {
  errors.push("cpf-intel-field fixture: mac_osr_three_layer_program_signoff_contract");
}

if (errors.length) {
  console.error("verify-mac-osr-three-layer-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-three-layer-program-signoff: ok (${contract})`);