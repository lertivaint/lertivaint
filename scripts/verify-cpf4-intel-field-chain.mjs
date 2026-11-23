#!/usr/bin/env node
/** CPF-4 Intel günlük zincir — smoke / Intel saha suite / doküman hizası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf4-intel-field-chain-v1";
const errors = [];

const intelRel = "scripts/mac-explorer-cpf4-intel-field-signoff-smoke.sh";
const intelPath = path.join(root, intelRel);
if (!fs.existsSync(intelPath)) {
  errors.push(`missing ${intelRel}`);
} else {
  const intel = fs.readFileSync(intelPath, "utf8");
  if (!intel.includes("verify-cpf4-intel-field-signoff.mjs")) {
    errors.push(`${intelRel}: must invoke verify-cpf4-intel-field-signoff.mjs`);
  }
  for (const dup of [
    "verify-cpf3-field-100-signoff.mjs",
    "verify-cpf4r7-program-signoff.mjs",
  ]) {
    if (intel.includes(dup)) {
      errors.push(`${intelRel}: must not duplicate ${dup} (use verify-cpf4-intel-field-signoff.mjs)`);
    }
  }
}

const suiteSh = path.join(root, "scripts/mac-explorer-intel-field-saha-suite.sh");
if (fs.existsSync(suiteSh)) {
  const suite = fs.readFileSync(suiteSh, "utf8");
  if (!suite.includes("mac-explorer-cpf4-intel-field-signoff-smoke.sh")) {
    errors.push("mac-explorer-intel-field-saha-suite.sh: missing cpf4 intel smoke");
  }
}

for (const doc of [
  "docs/MAC_EXPLORER_OPERATIONS.md",
  "docs/SHELL_COMPETITOR_PARITY.md",
]) {
  const docPath = path.join(root, doc);
  if (!fs.existsSync(docPath)) {
    errors.push(`missing ${doc}`);
  } else {
    const text = fs.readFileSync(docPath, "utf8");
    if (!text.includes(intelRel.replace("scripts/", ""))) {
      errors.push(`${doc}: CPF-4 Intel smoke reference missing`);
    }
    if (!text.includes(contract)) {
      errors.push(`${doc}: missing ${contract}`);
    }
    if (!text.includes("verify-cpf4-intel-field-signoff.mjs")) {
      errors.push(`${doc}: missing verify-cpf4-intel-field-signoff.mjs`);
    }
    if (!text.includes("shell_cpf4_intel_field_signoff_parity_status")) {
      errors.push(`${doc}: missing shell_cpf4_intel_field_signoff_parity_status`);
    }
  }
}

const signoffRs = path.join(root, "crates/lertiva-shell/src/cpf4_intel_field_signoff.rs");
if (!fs.existsSync(signoffRs)) {
  errors.push("cpf4_intel_field_signoff.rs missing");
}

if (errors.length) {
  console.error("verify-cpf4-intel-field-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf4-intel-field-chain: ok (${contract})`);