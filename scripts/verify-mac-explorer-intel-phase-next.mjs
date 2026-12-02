#!/usr/bin/env node
/** Repo kapısı — Intel Madde/Faz sıra operatör scripti. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-intel-phase-next-v1";
const errors = [];

const sh = path.join(root, "scripts/mac-explorer-intel-phase-next.sh");
if (!fs.existsSync(sh)) errors.push("missing intel-phase-next script");
else {
  const text = fs.readFileSync(sh, "utf8");
  for (const needle of [
    contract,
    "BEGIN_AGENT_INTEL_PHASE_NEXT",
    "madde5",
    "faz9",
    "günlük rutin",
    "pre-ship-program-closure.sh --mac-field",
  ]) {
    if (!text.includes(needle)) errors.push(`script missing ${needle}`);
  }
}

const gap = path.join(root, "docs/MAC_EXPLORER_INTEL_GAP_100.md");
if (!fs.readFileSync(gap, "utf8").includes("Madde 5")) errors.push("gap doc");

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (!fs.readFileSync(ops, "utf8").includes("Faz 2 — tab race")) errors.push("ops doc");

if (errors.length) {
  console.error("verify-mac-explorer-intel-phase-next: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-explorer-intel-phase-next: ok (${contract})`);