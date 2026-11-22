#!/usr/bin/env node
/** CPF-6 WC-4 — golden 50 katalog üretim doğrulaması + tam matris operatör yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf6-web-compat-wc4-golden-fifty-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf6-web-compat-wc4-golden-fifty-production-fixture.json",
  "crates/lertiva-shell/src/cpf6_web_compat_wc4_golden_fifty_production.rs",
  "scripts/verify-cpf6r4-golden-fifty.mjs",
  "scripts/mac-explorer-cpf6-golden-fifty-field-probe.mjs",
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
  path.join(root, "scripts/mac-explorer-cpf6-golden-fifty-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT")) {
  errors.push("golden-fifty-field-probe: CPF6_GOLDEN_FIFTY_FIELD_FULL_LIMIT missing");
}

const goldenPath = path.join(root, "testdata/web-compat/cpf6-golden-live-urls.json");
const golden = JSON.parse(fs.readFileSync(goldenPath, "utf8"));
if (!Array.isArray(golden.urls) || golden.urls.length !== 50) {
  errors.push("cpf6-golden-live-urls.json must list exactly 50 URLs");
}

const r4Verify = fs.readFileSync(
  path.join(root, "scripts/verify-cpf6r4-golden-fifty.mjs"),
  "utf8",
);
if (!r4Verify.includes("cpf6r4-golden-fifty-v1")) {
  errors.push("verify-cpf6r4-golden-fifty.mjs: contract marker missing");
}

if (errors.length) {
  console.error("verify-cpf6-web-compat-wc4-golden-fifty-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf6r4_", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf6_web_compat_wc4_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf6-web-compat-wc4-golden-fifty-production-gate: ok (${contract})`);