#!/usr/bin/env node
/** CPF-7 EX-3 — B10 ürün smoke üretim CI + tam ürün operatör yolu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-ex3-runtime-host-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf7-extensions-ex3-runtime-host-production-fixture.json",
  "crates/lertiva-shell/src/cpf7_extensions_ex3_runtime_host_production.rs",
  "scripts/run-extensions-product-smoke.sh",
  "scripts/mac-explorer-cpf7-runtime-host-field-probe.mjs",
  "docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md",
];

for (const rel of required) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const plan = fs.readFileSync(
  path.join(root, "docs/CPF7_EXTENSIONS_FIELD_100_PLAN.md"),
  "utf8",
);
if (!plan.includes(contract)) {
  errors.push(`CPF7_EXTENSIONS_FIELD_100_PLAN.md: missing ${contract}`);
}

const probe = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf7-runtime-host-field-probe.mjs"),
  "utf8",
);
if (!probe.includes("CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE")) {
  errors.push("runtime-host-field-probe: CPF7_RUNTIME_HOST_FIELD_PRODUCT_SMOKE missing");
}

if (errors.length) {
  console.error("verify-cpf7-extensions-ex3-runtime-host-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("bash scripts/run-extensions-product-smoke.sh", { stdio: "inherit", cwd: root });
execSync("cargo test -p lertiva-shell cpf7_extensions_ex3_", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf7-extensions-ex3-runtime-host-production-gate: ok (${contract})`);