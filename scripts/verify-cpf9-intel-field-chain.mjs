#!/usr/bin/env node
/** CPF-9 Intel günlük zincirin Sync/PWA aggregator ile hizası. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-intel-field-chain-v1";
const errors = [];

const intelRel = "scripts/mac-explorer-cpf9-intel-field-signoff-smoke.sh";
const intelPath = path.join(root, intelRel);
if (!fs.existsSync(intelPath)) {
  errors.push(`missing ${intelRel}`);
} else {
  const intel = fs.readFileSync(intelPath, "utf8");
  const usesIntelAggregator = intel.includes("verify-cpf9-intel-field-signoff.mjs");
  if (!usesIntelAggregator) {
    if (!intel.includes("verify-cpf9-sync-pwa.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf9-sync-pwa.mjs or verify-cpf9-intel-field-signoff.mjs`);
    }
    if (!intel.includes("verify-cpf9r7-program-signoff.mjs")) {
      errors.push(`${intelRel}: must invoke verify-cpf9r7-program-signoff.mjs or verify-cpf9-intel-field-signoff.mjs`);
    }
  } else if (!fs.existsSync(path.join(root, "scripts/verify-cpf9-intel-field-signoff.mjs"))) {
    errors.push("verify-cpf9-intel-field-signoff.mjs missing");
  }
  if (!intel.includes("mac-explorer-cpf9-b13-field-smoke.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf9-b13-field-smoke.sh`);
  }
  if (!intel.includes("mac-explorer-cpf9-pwa-field-smoke.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf9-pwa-field-smoke.sh`);
  }
  if (!intel.includes("mac-explorer-cpf9-c13-field-smoke.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf9-c13-field-smoke.sh`);
  }
  if (!intel.includes("mac-explorer-cpf9-production-gate-field-smoke.sh")) {
    errors.push(`${intelRel}: must invoke mac-explorer-cpf9-production-gate-field-smoke.sh`);
  }
  const duplicateVerifies = [
    "verify-c13-sync-competitor.mjs",
    "verify-b13-sync-mvp.mjs",
  ];
  for (const dup of duplicateVerifies) {
    if (intel.includes(dup)) {
      errors.push(`${intelRel}: must not duplicate ${dup} (use verify-cpf9-sync-pwa.mjs)`);
    }
  }
}

const doc = path.join(root, "docs/CPF9_SYNC_100.md");
if (fs.existsSync(doc)) {
  const text = fs.readFileSync(doc, "utf8");
  if (!text.includes(intelRel.replace("scripts/", ""))) {
    errors.push("CPF9_SYNC_100.md: Intel field script reference missing");
  }
  if (!text.includes(contract)) {
    errors.push(`CPF9_SYNC_100.md: missing ${contract}`);
  }
}

const suiteSh = path.join(root, "scripts/mac-explorer-intel-field-saha-suite.sh");
if (fs.existsSync(suiteSh)) {
  const suite = fs.readFileSync(suiteSh, "utf8");
  if (!suite.includes("mac-explorer-cpf9-intel-field-signoff-smoke.sh")) {
    errors.push("mac-explorer-intel-field-saha-suite.sh: missing cpf9 intel smoke");
  }
}

for (const doc of [
  "docs/MAC_EXPLORER_OPERATIONS.md",
  "docs/SHELL_COMPETITOR_PARITY.md",
]) {
  const docPath = path.join(root, doc);
  if (fs.existsSync(docPath)) {
    const text = fs.readFileSync(docPath, "utf8");
    if (!text.includes("verify-cpf9-intel-field-signoff.mjs")) {
      errors.push(`${doc}: missing verify-cpf9-intel-field-signoff.mjs`);
    }
    if (!text.includes("shell_cpf9_intel_field_signoff_parity_status")) {
      errors.push(`${doc}: missing shell_cpf9_intel_field_signoff_parity_status`);
    }
  }
}

const signoffRs = path.join(root, "crates/lertiva-shell/src/cpf9_intel_field_signoff.rs");
if (!fs.existsSync(signoffRs)) {
  errors.push("cpf9_intel_field_signoff.rs missing");
}

if (errors.length) {
  console.error("verify-cpf9-intel-field-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf9-intel-field-chain: ok (${contract})`);