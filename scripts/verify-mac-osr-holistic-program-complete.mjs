#!/usr/bin/env node
/** P22 — OSR üç katman holistik program kapanışı (P0–P21). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-holistic-program-complete-p22-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_OSR_HOLISTIC_PROGRAM_COMPLETE_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_HOLISTIC_PROGRAM_COMPLETE_CONTRACT");
}

const completeSh = path.join(
  root,
  "scripts/mac-explorer-osr-holistic-program-complete.sh",
);
if (!fs.existsSync(completeSh)) {
  errors.push("mac-explorer-osr-holistic-program-complete.sh missing");
} else {
  const sh = fs.readFileSync(completeSh, "utf8");
  const strictSh = fs.readFileSync(
    path.join(root, "scripts/mac-explorer-osr-strict-three-layer-gate.sh"),
    "utf8",
  );
  if (!strictSh.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
    errors.push("strict-three-layer-gate.sh: CPF-2/CPF-3 bridge");
  }
  if (!strictSh.includes("verify-mac-osr-strict-three-layer-gate.mjs")) {
    errors.push("strict-three-layer-gate.sh: repo verify");
  }
  for (const needle of [
    contract,
    "mac-explorer-osr-program-signoff-chain.sh",
    "verify-cpf2-cpf3-tab-sync-bridge.mjs",
    "--mac-field",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`holistic-program-complete.sh: missing ${needle}`);
    }
  }
}

const gate = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"),
  "utf8",
);
if (!gate.includes("verify-mac-osr-holistic-program-complete.mjs")) {
  errors.push("intel-daily-ship-gate: P22 verify");
}
if (!gate.includes("LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT")) {
  errors.push("intel-daily-ship-gate: three-layer strict ship gate");
}
if (!gate.includes("mac-explorer-osr-strict-three-layer-gate.sh")) {
  errors.push("intel-daily-ship-gate: strict three-layer gate script");
}
if (!gate.includes("verify-mac-osr-daily-driver-holistic-wave.mjs")) {
  errors.push("intel-daily-ship-gate: P23 holistic wave verify");
}
const strictGatePath = path.join(root, "scripts/mac-explorer-osr-strict-three-layer-gate.sh");
if (!fs.existsSync(strictGatePath)) {
  errors.push("mac-explorer-osr-strict-three-layer-gate.sh missing");
}

const chainVerify = fs.readFileSync(
  path.join(root, "scripts/verify-mac-osr-program-signoff-chain.mjs"),
  "utf8",
);
if (!chainVerify.includes("verify-mac-osr-holistic-program-complete.mjs")) {
  errors.push("program-signoff-chain verify: P22 hook");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P22")) {
  errors.push("osr-three-layer-tab-sync.md: P22");
}
if (!doc.includes("verify-cpf2-cpf3-tab-sync-bridge.mjs")) {
  errors.push("osr-three-layer-tab-sync.md: CPF-2/CPF-3 tab-sync bridge");
}

const ops = fs.readFileSync(
  path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"),
  "utf8",
);
if (!ops.includes("mac-explorer-osr-holistic-program-complete")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: P22 operator script");
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/cpf-intel-field-program-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.mac_osr_holistic_program_complete_contract !== contract) {
  errors.push("cpf-intel-field fixture: mac_osr_holistic_program_complete_contract");
}

if (errors.length) {
  console.error("verify-mac-osr-holistic-program-complete: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-holistic-program-complete: ok (${contract})`);