#!/usr/bin/env node
/** CPF-6 WC-5 — kırılma raporu üretim yüzeyi + operatör regression URL yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-wc5-breakage-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf6-web-compat-wc5-breakage-production-fixture.json",
  "crates/lertiva-shell/src/cpf6_web_compat_wc5_breakage_production.rs",
  ".github/ISSUE_TEMPLATE/web-compat-regression.yml",
  "scripts/mac-explorer-cpf6-breakage-field-probe.mjs",
  "docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF6_WEB_COMPAT_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`CPF6_WEB_COMPAT_FIELD_100_PLAN.md: missing ${contract}`);
}

const probe = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf6-breakage-field-probe.mjs"),
  "utf8",
);
for (const env of ["CPF6_BREAKAGE_REGRESSION_URL", "CPF6_BREAKAGE_FIXTURE_ID"]) {
  if (!probe.includes(env)) {
    errors.push(`breakage-field-probe: ${env} missing`);
  }
}

const template = fs.readFileSync(
  path.join(root, ".github/ISSUE_TEMPLATE/web-compat-regression.yml"),
  "utf8",
);
for (const key of ["regression_url", "fixture_id", "shell_fix_wave"]) {
  if (!template.includes(key)) {
    errors.push(`web-compat-regression.yml: missing ${key}`);
  }
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-wc5-breakage-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf6r2_", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf6_web_compat_wc5_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf6-web-compat-wc5-breakage-production-gate: ok (${contract})`);