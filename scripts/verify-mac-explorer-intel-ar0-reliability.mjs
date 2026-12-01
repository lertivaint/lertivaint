#!/usr/bin/env node
/** Repo kapısı — AR-0 mimari güvenilirlik tek tur scripti. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-intel-ar0-reliability-v1";
const errors = [];

const sh = path.join(root, "scripts/mac-explorer-intel-ar0-reliability-baseline.sh");
if (!fs.existsSync(sh)) errors.push("missing ar0 reliability script");
else {
  const text = fs.readFileSync(sh, "utf8");
  for (const needle of [
    contract,
    "BEGIN_AGENT_INTEL_AR0_REPORT",
    "END_AGENT_INTEL_AR0_REPORT",
    "G1_sekme_sync",
    "cpf5-sandbox-r2-cef-field-v1",
    "cpf1-cold-boot-last.json",
    "mac-explorer-field-baseline.sh",
    "mac-explorer-intel-phase-next.sh",
    "intel-ar0-reliability-last.json",
  ]) {
    if (!text.includes(needle)) errors.push(`script missing ${needle}`);
  }
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (!fs.readFileSync(ops, "utf8").includes("mac-explorer-intel-ar0-reliability-baseline.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: ar0 script");
}

if (errors.length) {
  console.error("verify-mac-explorer-intel-ar0-reliability: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-explorer-intel-ar0-reliability: ok (${contract})`);