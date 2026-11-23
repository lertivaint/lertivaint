#!/usr/bin/env node
/** CPF-10 Intel günlük zincirin dağıtım aggregator ile hizası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf10-intel-field-chain-v1";
const errors = [];

const intelRel = "scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh";
const intelPath = path.join(root, intelRel);
if (!fs.existsSync(intelPath)) {
  errors.push(`missing ${intelRel}`);
} else {
  const intel = fs.readFileSync(intelPath, "utf8");
  const usesIntelAggregator = intel.includes("verify-cpf10-intel-field-signoff.mjs");
  if (!usesIntelAggregator) {
    if (!intel.includes("verify-cpf10-distribution.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf10-distribution.mjs or verify-cpf10-intel-field-signoff.mjs`);
    }
    if (!intel.includes("verify-cpf10r7-program-signoff.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf10r7-program-signoff.mjs or verify-cpf10-intel-field-signoff.mjs`);
    }
  } else if (!fs.existsSync(path.join(root, "scripts/verify-cpf10-intel-field-signoff.mjs"))) {
    errors.push("verify-cpf10-intel-field-signoff.mjs missing");
  }
  if (!intel.includes("run-distribution-product-smoke.sh")) {
    errors.push(`${intelRel}: must invoke run-distribution-product-smoke.sh on Mac`);
  }
  const duplicateVerifies = [
    "verify-c7-distribution-competitor.mjs",
    "verify-b7-distribution-product.mjs",
  ];
  for (const dup of duplicateVerifies) {
    if (intel.includes(dup)) {
      errors.push(`${intelRel}: must not duplicate ${dup} (use verify-cpf10-distribution.mjs)`);
    }
  }
}

for (const doc of ["docs/DISTRIBUTION_COMPETITOR_PARITY.md", "docs/DISTRIBUTION_PRODUCTION.md"]) {
  const docPath = path.join(root, doc);
  if (!fs.existsSync(docPath)) {
    errors.push(`missing ${doc}`);
  } else {
    const text = fs.readFileSync(docPath, "utf8");
    if (!text.includes(intelRel.replace("scripts/", ""))) {
      errors.push(`${doc}: Intel field script reference missing`);
    }
    if (!text.includes(contract)) {
      errors.push(`${doc}: missing ${contract}`);
    }
  }
}

const suiteSh = path.join(root, "scripts/mac-explorer-intel-field-saha-suite.sh");
if (fs.existsSync(suiteSh)) {
  const suite = fs.readFileSync(suiteSh, "utf8");
  if (!suite.includes("mac-explorer-cpf10-intel-field-signoff-smoke.sh")) {
    errors.push("mac-explorer-intel-field-saha-suite.sh: missing cpf10 intel smoke");
  }
}

for (const doc of [
  "docs/MAC_EXPLORER_OPERATIONS.md",
  "docs/SHELL_COMPETITOR_PARITY.md",
]) {
  const docPath = path.join(root, doc);
  if (fs.existsSync(docPath)) {
    const text = fs.readFileSync(docPath, "utf8");
    if (!text.includes("verify-cpf10-intel-field-signoff.mjs")) {
      errors.push(`${doc}: missing verify-cpf10-intel-field-signoff.mjs`);
    }
    if (!text.includes("shell_cpf10_intel_field_signoff_parity_status")) {
      errors.push(`${doc}: missing shell_cpf10_intel_field_signoff_parity_status`);
    }
  }
}

const signoffRs = path.join(root, "crates/lertiva-shell/src/cpf10_intel_field_signoff.rs");
if (!fs.existsSync(signoffRs)) {
  errors.push("cpf10_intel_field_signoff.rs missing");
}

if (errors.length) {
  console.error("verify-cpf10-intel-field-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf10-intel-field-chain: ok (${contract})`);