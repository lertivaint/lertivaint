#!/usr/bin/env node
/** CPF-9 SP-0 — saha %100 faz planı kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf9-sync-field-100-plan-v1";
const errors = [];

const planPath = path.join(root, "docs/CPF9_SYNC_FIELD_100_PLAN.md");
if (!fs.existsSync(planPath)) {
  errors.push("missing docs/CPF9_SYNC_FIELD_100_PLAN.md");
} else {
  const plan = fs.readFileSync(planPath, "utf8");
  if (!plan.includes(contract)) {
    errors.push(`plan doc: missing contract ${contract}`);
  }
  if (!plan.includes("cpf9-intel-field-chain-v1")) {
    errors.push("plan doc: missing cpf9-intel-field-chain-v1");
  }
  if (!plan.includes("verify-cpf9-sync-sp2-b13-production-gate.mjs")) {
    errors.push("plan doc: missing verify-cpf9-sync-sp2-b13-production-gate.mjs");
  }
  if (!plan.includes("cpf9-sync-b13-field-v1")) {
    errors.push("plan doc: missing cpf9-sync-b13-field-v1");
  }
  if (!plan.includes("verify-cpf9-sync-sp3-pwa-production-gate.mjs")) {
    errors.push("plan doc: missing verify-cpf9-sync-sp3-pwa-production-gate.mjs");
  }
  if (!plan.includes("cpf9-sync-pwa-field-v1")) {
    errors.push("plan doc: missing cpf9-sync-pwa-field-v1");
  }
  if (!plan.includes("verify-cpf9-sync-sp4-c13-production-gate.mjs")) {
    errors.push("plan doc: missing verify-cpf9-sync-sp4-c13-production-gate.mjs");
  }
  if (!plan.includes("cpf9-sync-c13-field-v1")) {
    errors.push("plan doc: missing cpf9-sync-c13-field-v1");
  }
  if (!plan.includes("verify-cpf9-sync-sp5-production-gate.mjs")) {
    errors.push("plan doc: missing verify-cpf9-sync-sp5-production-gate.mjs");
  }
  if (!plan.includes("cpf9-sync-production-gate-field-v1")) {
    errors.push("plan doc: missing cpf9-sync-production-gate-field-v1");
  }
  if (!plan.includes("cpf9-sync-field-100-signoff-v1")) {
    errors.push("plan doc: missing cpf9-sync-field-100-signoff-v1");
  }
  if (!plan.includes("verify-cpf9-sync-sp6-field-100-signoff.mjs")) {
    errors.push("plan doc: missing verify-cpf9-sync-sp6-field-100-signoff.mjs");
  }
  if (!plan.includes("mac-explorer-cpf9-sync-field-100-signoff.sh")) {
    errors.push("plan doc: missing mac-explorer-cpf9-sync-field-100-signoff.sh");
  }
  for (const phase of ["SP-0", "SP-1", "SP-2", "SP-3", "SP-4", "SP-5", "SP-6"]) {
    if (!plan.includes(phase)) {
      errors.push(`plan doc: missing phase section ${phase}`);
    }
  }
}

const gapsPath = path.join(root, "docs/CODE_GAPS_FAZ_PLAN.md");
if (fs.existsSync(gapsPath)) {
  const gaps = fs.readFileSync(gapsPath, "utf8");
  if (!gaps.includes("CPF9_SYNC_FIELD_100_PLAN")) {
    errors.push("CODE_GAPS_FAZ_PLAN.md: link to CPF9_SYNC_FIELD_100_PLAN missing");
  }
}

const cpf9 = path.join(root, "docs/CPF9_SYNC_100.md");
if (fs.existsSync(cpf9)) {
  const doc = fs.readFileSync(cpf9, "utf8");
  if (!doc.includes("CPF9_SYNC_FIELD_100_PLAN")) {
    errors.push("CPF9_SYNC_100.md: field 100 plan reference missing");
  }
} else {
  errors.push("missing docs/CPF9_SYNC_100.md");
}

if (errors.length) {
  console.error("verify-cpf9-sync-field-100-plan: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf9-intel-field-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf9-sync-field-100-plan: ok (${contract})`);