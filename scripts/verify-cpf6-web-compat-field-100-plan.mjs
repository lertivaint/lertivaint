#!/usr/bin/env node
/** CPF-6 WC-0 — saha %100 faz planı kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-field-100-plan-v1";
const errors = [];

const planPath = path.join(root, "docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md");
if (!fs.existsSync(planPath)) {
  errors.push("missing docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md");
} else {
  const plan = fs.readFileSync(planPath, "utf8");
  if (!plan.includes(contract)) {
    errors.push(`plan doc: missing contract ${contract}`);
  }
  if (!plan.includes("cpf6-intel-field-chain-v1")) {
    errors.push("plan doc: missing cpf6-intel-field-chain-v1");
  }
  if (!plan.includes("cpf6-web-compat-wc2-production-v1")) {
    errors.push("plan doc: missing cpf6-web-compat-wc2-production-v1");
  }
  if (!plan.includes("cpf6-web-compat-wc3-wpt-production-v1")) {
    errors.push("plan doc: missing cpf6-web-compat-wc3-wpt-production-v1");
  }
  if (!plan.includes("cpf6-web-compat-wc4-golden-fifty-production-v1")) {
    errors.push("plan doc: missing cpf6-web-compat-wc4-golden-fifty-production-v1");
  }
  if (!plan.includes("cpf6-web-compat-wc5-breakage-production-v1")) {
    errors.push("plan doc: missing cpf6-web-compat-wc5-breakage-production-v1");
  }
  if (!plan.includes("cpf6-web-compat-field-100-signoff-v1")) {
    errors.push("plan doc: missing future cpf6-web-compat-field-100-signoff-v1");
  }
  for (const phase of ["WC-0", "WC-1", "WC-2", "WC-3", "WC-4", "WC-5", "WC-6"]) {
    if (!plan.includes(phase)) {
      errors.push(`plan doc: missing phase section ${phase}`);
    }
  }
}

const gapsPath = path.join(root, "docs/CODE_GAPS_FAZ_PLAN.md");
if (fs.existsSync(gapsPath)) {
  const gaps = fs.readFileSync(gapsPath, "utf8");
  if (!gaps.includes("CPF6_WEB_COMPAT_FIELD_100_PLAN")) {
    errors.push("CODE_GAPS_FAZ_PLAN.md: link to CPF6_WEB_COMPAT_FIELD_100_PLAN missing");
  }
}

const cpf6 = path.join(root, "docs/CPF6_WEB_COMPAT_100.md");
if (fs.existsSync(cpf6)) {
  const doc = fs.readFileSync(cpf6, "utf8");
  if (!doc.includes("CPF6_WEB_COMPAT_FIELD_100_PLAN")) {
    errors.push("CPF6_WEB_COMPAT_100.md: field 100 plan reference missing");
  }
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-field-100-plan: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf6-intel-field-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf6-web-compat-field-100-plan: ok (${contract})`);