#!/usr/bin/env node
/** Intel saha program zinciri — smoke / ship-lock / doküman hizası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf-intel-field-program-chain-v1";
const errors = [];

const intelRel = "scripts/mac-explorer-cpf-intel-field-program-signoff-smoke.sh";
const intelPath = path.join(root, intelRel);
if (!fs.existsSync(intelPath)) {
  errors.push(`missing ${intelRel}`);
} else {
  const intel = fs.readFileSync(intelPath, "utf8");
  if (!intel.includes("verify-cpf-intel-field-program-signoff.mjs")) {
    errors.push(`${intelRel}: must invoke verify-cpf-intel-field-program-signoff.mjs`);
  }
  for (const dup of [
    "verify-cpf12-intel-field-signoff.mjs",
    "verify-cpfprogramr7-program-signoff.mjs",
  ]) {
    if (intel.includes(dup)) {
      errors.push(`${intelRel}: must not duplicate ${dup} (use verify-cpf-intel-field-program-signoff.mjs)`);
    }
  }
}

const shipLock = path.join(root, "scripts/cpf0-ship-lock-verify.sh");
if (!fs.existsSync(shipLock)) {
  errors.push("cpf0-ship-lock-verify.sh missing");
} else {
  const lock = fs.readFileSync(shipLock, "utf8");
  if (!lock.includes("verify-cpf-intel-field-program-chain.mjs")) {
    errors.push("cpf0-ship-lock-verify.sh: missing verify-cpf-intel-field-program-chain.mjs");
  }
  if (!lock.includes("verify-mac-osr-program-signoff.mjs")) {
    errors.push("cpf0-ship-lock-verify.sh: missing verify-mac-osr-program-signoff.mjs");
  }
}

const bridge = path.join(root, "scripts/verify-mac-osr-intel-field-bridge.mjs");
if (!fs.existsSync(bridge)) {
  errors.push("verify-mac-osr-intel-field-bridge.mjs missing");
} else {
  const bridgeSrc = fs.readFileSync(bridge, "utf8");
  if (!bridgeSrc.includes("mac-osr-intel-field-bridge-p8-v1")) {
    errors.push("verify-mac-osr-intel-field-bridge: contract marker");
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
      errors.push(`${doc}: Intel program smoke reference missing`);
    }
    if (!text.includes(contract)) {
      errors.push(`${doc}: missing ${contract}`);
    }
    if (!text.includes("verify-cpf-intel-field-program-signoff.mjs")) {
      errors.push(`${doc}: missing verify-cpf-intel-field-program-signoff.mjs`);
    }
    if (!text.includes("shell_cpf_intel_field_program_parity_status")) {
      errors.push(`${doc}: missing shell_cpf_intel_field_program_parity_status`);
    }
  }
}

const signoffRs = path.join(root, "crates/lertiva-shell/src/cpf_intel_field_program_signoff.rs");
if (!fs.existsSync(signoffRs)) {
  errors.push("cpf_intel_field_program_signoff.rs missing");
}

if (errors.length) {
  console.error("verify-cpf-intel-field-program-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf-intel-field-program-chain: ok (${contract})`);