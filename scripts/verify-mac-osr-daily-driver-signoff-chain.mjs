#!/usr/bin/env node
/** P5 — OSR günlük sürücü sign-off zinciri repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const contract = "mac-osr-daily-driver-signoff-chain-v1";
const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (
  !lib.includes(
    `MAC_OSR_DAILY_DRIVER_SIGNOFF_CHAIN_CONTRACT: &str =\n    "${contract}"`,
  ) &&
  !lib.includes(`MAC_OSR_DAILY_DRIVER_SIGNOFF_CHAIN_CONTRACT: &str = "${contract}"`)
) {
  errors.push("lib.rs: MAC_OSR_DAILY_DRIVER_SIGNOFF_CHAIN_CONTRACT");
}

const chainSh = path.join(
  root,
  "scripts/mac-explorer-osr-daily-driver-signoff-chain.sh",
);
if (!fs.existsSync(chainSh)) {
  errors.push("mac-explorer-osr-daily-driver-signoff-chain.sh missing");
} else {
  const chain = fs.readFileSync(chainSh, "utf8");
  if (!chain.includes(contract)) {
    errors.push("chain script: contract string");
  }
  if (!chain.includes("verify-mac-osr-tab-sync-signoff.mjs")) {
    errors.push("chain script: tab sync verify");
  }
  if (!chain.includes("mac-explorer-osr-tab-field-signoff.sh")) {
    errors.push("chain script: field signoff hook");
  }
  if (!chain.includes("mac-explorer-osr-program-signoff.sh")) {
    errors.push("chain script: P6 program signoff");
  }
}

const doc = path.join(root, "docs/osr-three-layer-tab-sync.md");
if (!fs.readFileSync(doc, "utf8").includes("P5")) {
  errors.push("docs/osr-three-layer-tab-sync.md: P5 section");
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (!fs.readFileSync(ops, "utf8").includes("mac-explorer-osr-daily-driver-signoff-chain")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: P5 chain reference");
}

if (errors.length) {
  console.error("verify-mac-osr-daily-driver-signoff-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-mac-osr-daily-driver-signoff-chain: ok");