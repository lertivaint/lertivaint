#!/usr/bin/env node
/** CPF-5 SF-1.2 — Intel günlük zincirinin security aggregator ile hizası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-sf1-intel-field-chain-v1";
const errors = [];

const intelRel = "scripts/mac-explorer-cpf5-intel-field-signoff-smoke.sh";
const intelPath = path.join(root, intelRel);
if (!fs.existsSync(intelPath)) {
  errors.push(`missing ${intelRel}`);
} else {
  const intel = fs.readFileSync(intelPath, "utf8");
  const usesIntelAggregator = intel.includes("verify-cpf5-intel-field-signoff.mjs");
  if (!usesIntelAggregator) {
    if (!intel.includes("verify-cpf5-sandbox-security.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf5-sandbox-security.mjs or verify-cpf5-intel-field-signoff.mjs`);
    }
    if (!intel.includes("verify-cpf5r7-program-signoff.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf5r7-program-signoff.mjs or verify-cpf5-intel-field-signoff.mjs`);
    }
  } else if (!fs.existsSync(path.join(root, "scripts/verify-cpf5-intel-field-signoff.mjs"))) {
    errors.push("verify-cpf5-intel-field-signoff.mjs missing");
  }
  if (!intel.includes("mac-explorer-cpf5-sandbox-field-100-signoff.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf5-sandbox-field-100-signoff.sh`);
  }
  if (!intel.includes("mac-explorer-cpf5-sandbox-program-r6-signoff.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf5-sandbox-program-r6-signoff.sh`);
  }
  const duplicateVerifies = [
    "verify-cpf5r0-sandbox-platform.mjs",
    "verify-cpf5r1-macos-sandbox.mjs",
    "verify-cpf5r2-windows-sandbox.mjs",
    "verify-cpf5r3-security-panel.mjs",
    "verify-cpf5r4-sdl-release.mjs",
  ];
  for (const dup of duplicateVerifies) {
    if (intel.includes(dup)) {
      errors.push(`${intelRel}: must not duplicate ${dup} (use security aggregator)`);
    }
  }
}

const plan = path.join(root, "docs/CPF5_SANDBOX_FIELD_100_PLAN.md");
if (fs.existsSync(plan)) {
  const text = fs.readFileSync(plan, "utf8");
  if (!text.includes(intelRel.replace("scripts/", ""))) {
    errors.push("CPF5_SANDBOX_FIELD_100_PLAN.md: SF-1.2 intel script reference missing");
  }
  if (!text.includes(contract)) {
    errors.push(`plan missing ${contract}`);
  }
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-sf1-intel-field-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf5-sandbox-sf1-intel-field-chain: ok (${contract})`);