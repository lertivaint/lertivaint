#!/usr/bin/env node
/** CPF-6 Intel günlük zincirinin web-compat aggregator ile hizası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-intel-field-chain-v1";
const errors = [];

const intelRel = "scripts/mac-explorer-cpf6-intel-field-signoff-smoke.sh";
const intelPath = path.join(root, intelRel);
if (!fs.existsSync(intelPath)) {
  errors.push(`missing ${intelRel}`);
} else {
  const intel = fs.readFileSync(intelPath, "utf8");
  const usesIntelAggregator = intel.includes("verify-cpf6-intel-field-signoff.mjs");
  if (!usesIntelAggregator) {
    if (!intel.includes("verify-cpf6-web-compat.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf6-web-compat.mjs or verify-cpf6-intel-field-signoff.mjs`);
    }
    if (!intel.includes("verify-cpf6r7-program-signoff.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf6r7-program-signoff.mjs or verify-cpf6-intel-field-signoff.mjs`);
    }
  } else if (!fs.existsSync(path.join(root, "scripts/verify-cpf6-intel-field-signoff.mjs"))) {
    errors.push("verify-cpf6-intel-field-signoff.mjs missing");
  }
  if (!intel.includes("mac-explorer-cpf6-web-compat-program-r6-signoff.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf6-web-compat-program-r6-signoff.sh`);
  }
  if (!intel.includes("mac-explorer-cpf6-web-compat-field-100-signoff.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf6-web-compat-field-100-signoff.sh`);
  }
  for (const smoke of [
    "mac-explorer-cpf6-golden-field-smoke.sh",
    "mac-explorer-cpf6-wpt-field-smoke.sh",
    "mac-explorer-cpf6-golden-fifty-field-smoke.sh",
    "mac-explorer-cpf6-breakage-field-smoke.sh",
  ]) {
    if (!intel.includes(smoke)) {
      errors.push(`${intelRel}: must invoke ${smoke}`);
    }
  }
  const duplicateVerifies = [
    "verify-cpf6-web-compat-r0-baseline.mjs",
    "verify-cpf6-web-compat-r1-macos-ui.mjs",
    "verify-cpf6-web-compat-r2-golden-field.mjs",
    "verify-cpf6-web-compat-r3-wpt-field.mjs",
    "verify-cpf6-web-compat-r4-golden-fifty-field.mjs",
    "verify-cpf6-web-compat-r5-breakage-field.mjs",
  ];
  for (const dup of duplicateVerifies) {
    if (intel.includes(dup)) {
      errors.push(`${intelRel}: must not duplicate ${dup} (use verify-cpf6-web-compat.mjs)`);
    }
  }
}

const doc = path.join(root, "docs/CPF6_WEB_COMPAT_100.md");
if (fs.existsSync(doc)) {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes(intelRel.replace("scripts/", ""))) {
    errors.push("CPF6_WEB_COMPAT_100.md: Intel field script reference missing");
  }
  if (!text.includes(contract)) {
    errors.push(`CPF6_WEB_COMPAT_100.md: missing ${contract}`);
  }
}

if (errors.length) {
  console.error("verify-cpf6-intel-field-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf6-intel-field-chain: ok (${contract})`);