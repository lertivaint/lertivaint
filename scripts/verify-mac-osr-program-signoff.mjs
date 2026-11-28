#!/usr/bin/env node
/** P6 — OSR Mac program sign-off repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const contract = "mac-osr-program-signoff-v1";
const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_OSR_PROGRAM_SIGNOFF_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_OSR_PROGRAM_SIGNOFF_CONTRACT");
}

const progSh = path.join(root, "scripts/mac-explorer-osr-program-signoff.sh");
if (!fs.existsSync(progSh)) {
  errors.push("mac-explorer-osr-program-signoff.sh missing");
}

const chainSh = path.join(
  root,
  "scripts/mac-explorer-osr-daily-driver-signoff-chain.sh",
);
if (fs.existsSync(chainSh)) {
  const chain = fs.readFileSync(chainSh, "utf8");
  if (!chain.includes("mac-explorer-osr-program-signoff.sh")) {
    errors.push("daily-driver-chain: missing program signoff");
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/osr/mac-osr-program-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push("fixture: contract");
}
if (fixture.record.field_completeness_percent !== 100) {
  errors.push("fixture: field_completeness_percent");
}

if (!lib.includes("explorer-osr-daily-driver-signoff-last.json")) {
  errors.push("lib.rs: support_export explorer-osr-daily-driver-signoff-last.json");
}

if (errors.length) {
  console.error("verify-mac-osr-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-mac-osr-program-signoff: ok");