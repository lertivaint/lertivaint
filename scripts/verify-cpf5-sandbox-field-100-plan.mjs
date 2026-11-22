#!/usr/bin/env node
/** CPF-5 SF-0 — saha %100 faz planı kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf5-sandbox-field-100-plan-v1";
const errors = [];

const planPath = path.join(root, "docs/CPF5_SANDBOX_FIELD_100_PLAN.md");
if (!fs.existsSync(planPath)) {
  errors.push("missing docs/CPF5_SANDBOX_FIELD_100_PLAN.md");
} else {
  const plan = fs.readFileSync(planPath, "utf8");
  if (!plan.includes(contract)) {
    errors.push(`plan doc: missing contract ${contract}`);
  }
  if (!plan.includes("cpf5-sandbox-sf2-production-v1")) {
    errors.push("plan doc: missing cpf5-sandbox-sf2-production-v1");
  }
  if (!plan.includes("cpf5-sandbox-sf3-linux-seccomp-v1")) {
    errors.push("plan doc: missing cpf5-sandbox-sf3-linux-seccomp-v1");
  }
  if (!plan.includes("cpf5-sandbox-sf4-windows-job-v1")) {
    errors.push("plan doc: missing cpf5-sandbox-sf4-windows-job-v1");
  }
  if (!plan.includes("cpf5-sandbox-sf5-cef-release-v1")) {
    errors.push("plan doc: missing cpf5-sandbox-sf5-cef-release-v1");
  }
  if (!plan.includes("cpf5-sandbox-field-100-signoff-v1")) {
    errors.push("plan doc: missing cpf5-sandbox-field-100-signoff-v1");
  }
  if (!plan.includes("cpf5-sandbox-sf1-intel-field-chain-v1")) {
    errors.push("plan doc: missing cpf5-sandbox-sf1-intel-field-chain-v1");
  }
  for (const phase of ["SF-0", "SF-1", "SF-2", "SF-3", "SF-4", "SF-5", "SF-6"]) {
    if (!plan.includes(phase)) {
      errors.push(`plan doc: missing phase section ${phase}`);
    }
  }
}

const gapsPath = path.join(root, "docs/CODE_GAPS_FAZ_PLAN.md");
if (fs.existsSync(gapsPath)) {
  const gaps = fs.readFileSync(gapsPath, "utf8");
  if (!gaps.includes("CPF5_SANDBOX_FIELD_100_PLAN")) {
    errors.push("CODE_GAPS_FAZ_PLAN.md: link to CPF5_SANDBOX_FIELD_100_PLAN missing");
  }
  if (gaps.includes("| Sandbox | ~25% |")) {
    errors.push("CODE_GAPS_FAZ_PLAN.md: Sandbox row still ~25% (stale)");
  }
}

const cpf5 = path.join(root, "docs/CPF5_SANDBOX_100.md");
if (fs.existsSync(cpf5)) {
  const doc = fs.readFileSync(cpf5, "utf8");
  if (!doc.includes("CPF5_SANDBOX_FIELD_100_PLAN")) {
    errors.push("CPF5_SANDBOX_100.md: field 100 plan reference missing");
  }
}

if (errors.length) {
  console.error("verify-cpf5-sandbox-field-100-plan: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf5-sandbox-sf1-intel-field-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf5-sandbox-field-100-plan: ok (${contract})`);