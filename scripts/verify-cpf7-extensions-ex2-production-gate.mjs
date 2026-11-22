#!/usr/bin/env node
/** CPF-7 EX-2 — uzantılar üretim kapısı (ayar + strict + sideload ack sync). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf7-extensions-ex2-production-v1";
const errors = [];

const required = [
  "testdata/shell/cpf7-extensions-ex2-production-fixture.json",
  "crates/lertiva-shell/src/cpf7_extensions_ex2_production.rs",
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

for (const ftl of ["en.ftl", "tr.ftl"]) {
  const text = fs.readFileSync(
    path.join(root, "apps/explorer-desktop/ui/locales", ftl),
    "utf8",
  );
  if (!text.includes("shell-settings-production-extensions")) {
    errors.push(`${ftl}: shell-settings-production-extensions missing`);
  }
}

if (errors.length) {
  console.error("verify-cpf7-extensions-ex2-production-gate: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-shell cpf7_extensions_ex2_", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-extensions ex2_production_extensions --quiet", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf7-extensions-ex2-production-gate: ok (${contract})`);