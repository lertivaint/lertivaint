#!/usr/bin/env node
/** CPF-7 EX-0 — saha %100 faz planı kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-field-100-plan-v1";
const errors = [];

const planPath = path.join(root, "docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md");
if (!fs.existsSync(planPath)) {
  errors.push("missing docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md");
} else {
  const plan = fs.readFileSync(planPath, "utf8");
  if (!plan.includes(contract)) {
    errors.push(`plan doc: missing contract ${contract}`);
  }
  if (!plan.includes("cpf7-intel-field-chain-v1")) {
    errors.push("plan doc: missing cpf7-intel-field-chain-v1");
  }
  if (!plan.includes("cpf7-extensions-field-100-signoff-v1")) {
    errors.push("plan doc: missing future cpf7-extensions-field-100-signoff-v1");
  }
  for (const phase of ["EX-0", "EX-1", "EX-2", "EX-3", "EX-4", "EX-5", "EX-6"]) {
    if (!plan.includes(phase)) {
      errors.push(`plan doc: missing phase section ${phase}`);
    }
  }
}

const gapsPath = path.join(root, "docs/CODE_GAPS_FAZ_PLAN.md");
if (fs.existsSync(gapsPath)) {
  const gaps = fs.readFileSync(gapsPath, "utf8");
  if (!gaps.includes("CPF7_EXTENSIONS_FIELD_100_PLAN")) {
    errors.push("CODE_GAPS_FAZ_PLAN.md: link to CPF7_EXTENSIONS_FIELD_100_PLAN missing");
  }
}

const cpf7 = path.join(root, "docs/CPF7_EXTENSIONS_100.md");
if (fs.existsSync(cpf7)) {
  const doc = fs.readFileSync(cpf7, "utf8");
  if (!doc.includes("CPF7_EXTENSIONS_FIELD_100_PLAN")) {
    errors.push("CPF7_EXTENSIONS_100.md: field 100 plan reference missing");
  }
}

if (errors.length) {
  console.error("verify-cpf7-extensions-field-100-plan: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf7-intel-field-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf7-extensions-field-100-plan: ok (${contract})`);