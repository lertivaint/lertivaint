#!/usr/bin/env node
/** CPF-7 Intel günlük zincirinin extensions aggregator ile hizası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-intel-field-chain-v1";
const errors = [];

const intelRel = "scripts/mac-explorer-cpf7-intel-field-signoff-smoke.sh";
const intelPath = path.join(root, intelRel);
if (!fs.existsSync(intelPath)) {
  errors.push(`missing ${intelRel}`);
} else {
  const intel = fs.readFileSync(intelPath, "utf8");
  const usesIntelAggregator = intel.includes("verify-cpf7-intel-field-signoff.mjs");
  if (!usesIntelAggregator) {
    if (!intel.includes("verify-cpf7-extensions.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf7-extensions.mjs or verify-cpf7-intel-field-signoff.mjs`);
    }
    if (!intel.includes("verify-cpf7r7-program-signoff.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf7r7-program-signoff.mjs or verify-cpf7-intel-field-signoff.mjs`);
    }
  } else if (!fs.existsSync(path.join(root, "scripts/verify-cpf7-intel-field-signoff.mjs"))) {
    errors.push("verify-cpf7-intel-field-signoff.mjs missing");
  }
  if (!intel.includes("mac-explorer-cpf7-extensions-program-r6-signoff.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf7-extensions-program-r6-signoff.sh`);
  }
  if (!intel.includes("mac-explorer-cpf7-extensions-field-100-signoff.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf7-extensions-field-100-signoff.sh`);
  }
  for (const smoke of [
    "mac-explorer-cpf7-runtime-host-field-smoke.sh",
    "mac-explorer-cpf7-sideload-field-smoke.sh",
    "mac-explorer-cpf7-golden-green-field-smoke.sh",
  ]) {
    if (!intel.includes(smoke)) {
      errors.push(`${intelRel}: must invoke ${smoke}`);
    }
  }
  const duplicateVerifies = [
    "verify-cpf7-extensions-r0-baseline.mjs",
    "verify-cpf7-extensions-r1-macos-ui.mjs",
    "verify-cpf7-extensions-r2-runtime-host-field.mjs",
    "verify-cpf7-extensions-r3-sideload-field.mjs",
    "verify-cpf7-extensions-r4-golden-green-field.mjs",
  ];
  for (const dup of duplicateVerifies) {
    if (intel.includes(dup)) {
      errors.push(`${intelRel}: must not duplicate ${dup} (use verify-cpf7-extensions.mjs)`);
    }
  }
}

const doc = path.join(root, "docs/CPF7_EXTENSIONS_100.md");
if (fs.existsSync(doc)) {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes(intelRel.replace("scripts/", ""))) {
    errors.push("CPF7_EXTENSIONS_100.md: Intel field script reference missing");
  }
  if (!text.includes(contract)) {
    errors.push(`CPF7_EXTENSIONS_100.md: missing ${contract}`);
  }
}

const suiteSh = path.join(root, "scripts/mac-explorer-intel-field-saha-suite.sh");
if (fs.existsSync(suiteSh)) {
  const suite = fs.readFileSync(suiteSh, "utf8");
  if (!suite.includes("mac-explorer-cpf7-intel-field-signoff-smoke.sh")) {
    errors.push("mac-explorer-intel-field-saha-suite.sh: missing cpf7 intel smoke");
  }
}

for (const doc of [
  "docs/MAC_EXPLORER_OPERATIONS.md",
  "docs/SHELL_COMPETITOR_PARITY.md",
]) {
  const docPath = path.join(root, doc);
  if (fs.existsSync(docPath)) {
    const text = fs.readFileSync(docPath, "utf8");
    if (!text.includes("verify-cpf7-intel-field-signoff.mjs")) {
      errors.push(`${doc}: missing verify-cpf7-intel-field-signoff.mjs`);
    }
    if (!text.includes("shell_cpf7_intel_field_signoff_parity_status")) {
      errors.push(`${doc}: missing shell_cpf7_intel_field_signoff_parity_status`);
    }
  }
}

const signoffRs = path.join(root, "crates/lertiva-shell/src/cpf7_intel_field_signoff.rs");
if (!fs.existsSync(signoffRs)) {
  errors.push("cpf7_intel_field_signoff.rs missing");
}

if (errors.length) {
  console.error("verify-cpf7-intel-field-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf7-intel-field-chain: ok (${contract})`);