#!/usr/bin/env node
/** CPF-8 DT-2 — B11 ürün smoke üretim CI + tam ürün operatör yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt2-b11-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf8-devtools-dt2-b11-production-fixture.json",
  "crates/lertiva-shell/src/cpf8_devtools_dt2_b11_production.rs",
  "scripts/run-devtools-product-smoke.sh",
  "scripts/mac-explorer-cpf8-b11-field-probe.mjs",
  "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`CPF8_DEVTOOLS_FIELD_100_PLAN.md: missing ${contract}`);
}

const probe = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf8-b11-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF8_B11_FIELD_PRODUCT_SMOKE")) {
  errors.push("b11-field-probe: CPF8_B11_FIELD_PRODUCT_SMOKE missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt2-b11-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("bash scripts/run-devtools-product-smoke.sh", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf8_devtools_dt2_", {
  stdio: "inherit",
  cwd: root,
});
execSync("node scripts/verify-cpf8-devtools-dt2-chain.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-devtools-dt2-b11-production-gate: ok (${contract})`);