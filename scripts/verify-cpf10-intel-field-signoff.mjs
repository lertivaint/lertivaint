#!/usr/bin/env node
/** CPF-10 Intel dağıtım saha — CPF-9 sonrası repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf10-intel-field-signoff-v1";
const errors = [];

for (const rel of [
  "testdata/shell/cpf10-intel-field-signoff-fixture.json",
  "scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh",
  "scripts/verify-cpf9-intel-field-signoff.mjs",
  "docs/DISTRIBUTION_COMPETITOR_PARITY.md",
  "docs/DISTRIBUTION_PRODUCTION.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/cpf10-intel-field-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}
if (fixture.depends_on !== "cpf9-intel-field-signoff-v1") {
  errors.push("fixture depends_on cpf9 intel field");
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf10-intel-field-signoff-smoke.sh"),
  "utf8",
);
if (!smoke.includes("verify-cpf10-intel-field-signoff.mjs")) {
  errors.push("cpf10 intel smoke: missing verify-cpf10-intel-field-signoff.mjs");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-cpf10-intel-field-signoff.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf10 intel field verify");
}

if (errors.length) {
  console.error("verify-cpf10-intel-field-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf9-intel-field-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf10-distribution.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf10r7-program-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});

console.log(`verify-cpf10-intel-field-signoff: ok (${contract})`);