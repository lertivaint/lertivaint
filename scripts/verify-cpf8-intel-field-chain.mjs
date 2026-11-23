#!/usr/bin/env node
/** CPF-8 Intel günlük zincirin DevTools aggregator ile hizası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-intel-field-chain-v1";
const errors = [];

const intelRel = "scripts/mac-explorer-cpf8-intel-field-signoff-smoke.sh";
const intelPath = path.join(root, intelRel);
if (!fs.existsSync(intelPath)) {
  errors.push(`missing ${intelRel}`);
} else {
  const intel = fs.readFileSync(intelPath, "utf8");
  const usesIntelAggregator = intel.includes("verify-cpf8-intel-field-signoff.mjs");
  if (!usesIntelAggregator) {
    if (!intel.includes("verify-cpf8-devtools.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf8-devtools.mjs or verify-cpf8-intel-field-signoff.mjs`);
    }
    if (!intel.includes("verify-cpf8r7-program-signoff.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf8r7-program-signoff.mjs or verify-cpf8-intel-field-signoff.mjs`);
    }
  } else if (!fs.existsSync(path.join(root, "scripts/verify-cpf8-intel-field-signoff.mjs"))) {
    errors.push("verify-cpf8-intel-field-signoff.mjs missing");
  }
  if (!intel.includes("mac-explorer-cpf8-devtools-program-r6-signoff.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf8-devtools-program-r6-signoff.sh`);
  }
  if (!intel.includes("mac-explorer-cpf8-devtools-field-100-signoff.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf8-devtools-field-100-signoff.sh`);
  }
  for (const smoke of [
    "mac-explorer-cpf8-b11-field-smoke.sh",
    "mac-explorer-cpf8-e11-field-smoke.sh",
    "mac-explorer-cpf8-c11-field-smoke.sh",
    "mac-explorer-cpf8-production-gate-field-smoke.sh",
  ]) {
    if (!intel.includes(smoke)) {
      errors.push(`${intelRel}: must invoke ${smoke}`);
    }
  }
  const duplicateVerifies = [
    "verify-cpf8-devtools-r0-baseline.mjs",
    "verify-cpf8-devtools-r1-macos-ui.mjs",
    "verify-cpf8-devtools-r2-b11-field.mjs",
    "verify-cpf8-devtools-r3-e11-field.mjs",
    "verify-cpf8-devtools-r4-c11-field.mjs",
    "verify-cpf8-devtools-r5-production-gate-field.mjs",
  ];
  for (const dup of duplicateVerifies) {
    if (intel.includes(dup)) {
      errors.push(`${intelRel}: must not duplicate ${dup} (use verify-cpf8-devtools.mjs)`);
    }
  }
}

const doc = path.join(root, "docs/CPF8_DEVTOOLS_100.md");
if (fs.existsSync(doc)) {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes(intelRel.replace("scripts/", ""))) {
    errors.push("CPF8_DEVTOOLS_100.md: Intel field script reference missing");
  }
  if (!text.includes(contract)) {
    errors.push(`CPF8_DEVTOOLS_100.md: missing ${contract}`);
  }
}

const suiteSh = path.join(root, "scripts/mac-explorer-intel-field-saha-suite.sh");
if (fs.existsSync(suiteSh)) {
  const suite = fs.readFileSync(suiteSh, "utf8");
  if (!suite.includes("mac-explorer-cpf8-intel-field-signoff-smoke.sh")) {
    errors.push("mac-explorer-intel-field-saha-suite.sh: missing cpf8 intel smoke");
  }
}

for (const doc of [
  "docs/MAC_EXPLORER_OPERATIONS.md",
  "docs/SHELL_COMPETITOR_PARITY.md",
]) {
  const docPath = path.join(root, doc);
  if (fs.existsSync(docPath)) {
    const text = fs.readFileSync(docPath, "utf8");
    if (!text.includes("verify-cpf8-intel-field-signoff.mjs")) {
      errors.push(`${doc}: missing verify-cpf8-intel-field-signoff.mjs`);
    }
    if (!text.includes("shell_cpf8_intel_field_signoff_parity_status")) {
      errors.push(`${doc}: missing shell_cpf8_intel_field_signoff_parity_status`);
    }
  }
}

const signoffRs = path.join(root, "crates/lertiva-shell/src/cpf8_intel_field_signoff.rs");
if (!fs.existsSync(signoffRs)) {
  errors.push("cpf8_intel_field_signoff.rs missing");
}

if (errors.length) {
  console.error("verify-cpf8-intel-field-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf8-intel-field-chain: ok (${contract})`);