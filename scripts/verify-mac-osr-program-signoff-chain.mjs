#!/usr/bin/env node
/** P21 — OSR üç katman program sign-off zinciri (P18–P20 saha). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-program-signoff-chain-p21-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_OSR_PROGRAM_SIGNOFF_CHAIN_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_PROGRAM_SIGNOFF_CHAIN_CONTRACT");
}
if (!lib.includes("mac-osr-three-layer-program-signoff.ok")) {
  errors.push("lib.rs: support_export mac-osr-three-layer-program-signoff.ok");
}

const chainSh = path.join(root, "scripts/mac-explorer-osr-program-signoff-chain.sh");
if (!fs.existsSync(chainSh)) {
  errors.push("mac-explorer-osr-program-signoff-chain.sh missing");
} else {
  const sh = fs.readFileSync(chainSh, "utf8");
  for (const needle of [
    contract,
    "mac-explorer-osr-three-layer-program-signoff.sh",
    "mac-explorer-intel-paste-report.sh",
    "LERTIVAINT_OSR_THREE_LAYER_PROGRAM_STRICT",
    "--mac-field",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`program-signoff-chain.sh: missing ${needle}`);
    }
  }
}

const recordSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-field-program-record.sh"),
  "utf8",
);
if (!recordSh.includes("mac-osr-three-layer-program-signoff.ok")) {
  errors.push("field-program-record: P21 stamp");
}

const paste = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-paste-report.sh"),
  "utf8",
);
if (!paste.includes("mac-osr-three-layer-program-signoff.ok")) {
  errors.push("intel-paste-report: P21 stamp listing");
}

const shipInt = fs.readFileSync(
  path.join(root, "scripts/verify-mac-osr-ship-lock-integration.mjs"),
  "utf8",
);
if (!shipInt.includes("verify-mac-osr-program-signoff-chain.mjs")) {
  errors.push("ship-lock-integration: P21 verify");
}

const gate = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"),
  "utf8",
);
if (!gate.includes("verify-mac-osr-program-signoff-chain.mjs")) {
  errors.push("intel-daily-ship-gate: P21 verify");
}

if (!fs.existsSync(path.join(root, "scripts/verify-mac-osr-holistic-program-complete.mjs"))) {
  errors.push("missing verify-mac-osr-holistic-program-complete.mjs (P22)");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P21")) {
  errors.push("osr-three-layer-tab-sync.md: P21");
}

if (errors.length) {
  console.error("verify-mac-osr-program-signoff-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-program-signoff-chain: ok (${contract})`);