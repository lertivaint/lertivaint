#!/usr/bin/env node
/** CPF-8 DT-0 — saha %100 faz planı kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-field-100-plan-v1";
const errors = [];

const planPath = path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md");
if (!fs.existsSync(planPath)) {
  errors.push("missing docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md");
} else {
  const plan = fs.readFileSync(planPath, "utf8");
  if (!plan.includes(contract)) {
    errors.push(`plan doc: missing contract ${contract}`);
  }
  if (!plan.includes("cpf8-intel-field-chain-v1")) {
    errors.push("plan doc: missing cpf8-intel-field-chain-v1");
  }
  if (!plan.includes("cpf8-devtools-dt2-b11-production-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt2-b11-production-v1");
  }
  if (!plan.includes("cpf8-devtools-dt3-e11-production-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt3-e11-production-v1");
  }
  if (!plan.includes("cpf8-devtools-dt4-c11-production-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt4-c11-production-v1");
  }
  if (!plan.includes("cpf8-devtools-dt5-production-gate-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt5-production-gate-v1");
  }
  if (!plan.includes("cpf8-devtools-field-100-signoff-v1")) {
    errors.push("plan doc: missing future cpf8-devtools-field-100-signoff-v1");
  }
  if (!plan.includes("cpf8-devtools-dt1-chain-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt1-chain-v1");
  }
  if (!plan.includes("cpf8-devtools-dt2-chain-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt2-chain-v1");
  }
  if (!plan.includes("cpf8-devtools-dt3-chain-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt3-chain-v1");
  }
  if (!plan.includes("cpf8-devtools-dt4-chain-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt4-chain-v1");
  }
  if (!plan.includes("cpf8-devtools-dt5-chain-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt5-chain-v1");
  }
  if (!plan.includes("cpf8-devtools-dt6-chain-v1")) {
    errors.push("plan doc: missing cpf8-devtools-dt6-chain-v1");
  }
  for (const phase of ["DT-0", "DT-1", "DT-2", "DT-3", "DT-4", "DT-5", "DT-6"]) {
    if (!plan.includes(phase)) {
      errors.push(`plan doc: missing phase section ${phase}`);
    }
  }
}

const gapsPath = path.join(root, "docs/CODE_GAPS_FAZ_PLAN.md");
if (fs.existsSync(gapsPath)) {
  const gaps = fs.readFileSync(gapsPath, "utf8");
  if (!gaps.includes("CPF8_DEVTOOLS_FIELD_100_PLAN")) {
    errors.push("CODE_GAPS_FAZ_PLAN.md: link to CPF8_DEVTOOLS_FIELD_100_PLAN missing");
  }
}

const cpf8 = path.join(root, "docs/CPF8_DEVTOOLS_100.md");
if (fs.existsSync(cpf8)) {
  const doc = fs.readFileSync(cpf8, "utf8");
  if (!doc.includes("CPF8_DEVTOOLS_FIELD_100_PLAN")) {
    errors.push("CPF8_DEVTOOLS_100.md: field 100 plan reference missing");
  }
}

if (errors.length) {
  console.error("verify-cpf8-devtools-field-100-plan: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf8-intel-field-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-ed0-elements-rubric.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-devtools-field-100-plan: ok (${contract})`);