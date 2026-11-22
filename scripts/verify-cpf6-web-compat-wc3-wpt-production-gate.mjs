#!/usr/bin/env node
/** CPF-6 WC-3 — WPT alt küme üretim CI + tam limit operatör yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-wc3-wpt-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf6-web-compat-wc3-wpt-production-fixture.json",
  "crates/lertiva-shell/src/cpf6_web_compat_wc3_wpt_production.rs",
  "scripts/verify-cpf6-wpt-subset.mjs",
  "scripts/mac-explorer-cpf6-wpt-field-probe.mjs",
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
  path.join(root, "scripts/mac-explorer-cpf6-wpt-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF6_WPT_FIELD_FULL_LIMIT")) {
  errors.push("wpt-field-probe: CPF6_WPT_FIELD_FULL_LIMIT missing");
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-wc3-wpt-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf6-wpt-subset.mjs", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf6_web_compat_wc3_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf6-web-compat-wc3-wpt-production-gate: ok (${contract})`);