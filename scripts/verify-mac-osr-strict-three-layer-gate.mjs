#!/usr/bin/env node
/** P22 — LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-strict-three-layer-gate-p22-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_OSR_STRICT_THREE_LAYER_GATE_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_STRICT_THREE_LAYER_GATE_CONTRACT");
}

const strictSh = path.join(root, "scripts/mac-explorer-osr-strict-three-layer-gate.sh");
if (!fs.existsSync(strictSh)) {
  errors.push("mac-explorer-osr-strict-three-layer-gate.sh missing");
} else {
  const sh = fs.readFileSync(strictSh, "utf8");
  if (!sh.includes(contract)) {
    errors.push("strict-three-layer-gate.sh: contract string");
  }
  for (const needle of [
    "verify-mac-osr-holistic-program-complete.mjs",
    "verify-cpf2-cpf3-tab-sync-bridge.mjs",
    "mac-osr-three-layer-program-signoff.ok",
    "explorer-osr-three-layer-program-record-last.json",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`strict-three-layer-gate.sh: missing ${needle}`);
    }
  }
}

const gate = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"),
  "utf8",
);
if (!gate.includes("mac-explorer-osr-strict-three-layer-gate.sh")) {
  errors.push("intel-daily-ship-gate: strict three-layer gate");
}

const holisticVerify = fs.readFileSync(
  path.join(root, "scripts/verify-mac-osr-holistic-program-complete.mjs"),
  "utf8",
);
if (!holisticVerify.includes("mac-explorer-osr-strict-three-layer-gate.sh")) {
  errors.push("verify-mac-osr-holistic-program-complete: strict gate hook");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("mac-osr-strict-three-layer-gate-p22-v1")) {
  errors.push("osr-three-layer-tab-sync.md: strict gate contract");
}

const shipLock = fs.readFileSync(
  path.join(root, "scripts/cpf0-ship-lock-verify.sh"),
  "utf8",
);
if (!shipLock.includes("verify-mac-osr-strict-three-layer-gate.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: strict gate verify");
}

const waveVerify = fs.readFileSync(
  path.join(root, "scripts/verify-mac-osr-daily-driver-holistic-wave.mjs"),
  "utf8",
);
if (!waveVerify.includes("verify-mac-osr-strict-three-layer-gate.mjs")) {
  errors.push("verify-mac-osr-daily-driver-holistic-wave: strict gate hook");
}

if (errors.length) {
  console.error("verify-mac-osr-strict-three-layer-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-strict-three-layer-gate: ok (${contract})`);