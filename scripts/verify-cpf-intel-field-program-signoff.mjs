#!/usr/bin/env node
/** CPF Intel saha program kapanışı — CPF-3…12 + CPF-PROGRAM-R-7. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf-intel-field-program-signoff-v1";
const errors = [];

for (const rel of [
  "testdata/shell/cpf-intel-field-program-signoff-fixture.json",
  "scripts/mac-explorer-cpf-intel-field-program-signoff-smoke.sh",
  "scripts/verify-cpf12-intel-field-signoff.mjs",
  "docs/SHELL_COMPETITOR_PARITY.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/shell/cpf-intel-field-program-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}
if (fixture.depends_on !== "cpf12-intel-field-signoff-v1") {
  errors.push("fixture depends_on cpf12 intel field");
}

const smoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cpf-intel-field-program-signoff-smoke.sh"),
  "utf8",
);
if (!smoke.includes("verify-cpf-intel-field-program-signoff.mjs")) {
  errors.push("intel program smoke: missing verify-cpf-intel-field-program-signoff.mjs");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-cpf-intel-field-program-signoff.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf intel field program verify");
}

if (errors.length) {
  console.error("verify-cpf-intel-field-program-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf12-intel-field-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpfprogramr7-program-signoff.mjs", {
  cwd: root,
  stdio: "inherit",
});

console.log(`verify-cpf-intel-field-program-signoff: ok (${contract})`);