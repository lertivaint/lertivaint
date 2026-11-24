#!/usr/bin/env node
/** CPF-3 Mac saha %100 — operatör signoff repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf3-fluidity-field-100-signoff-v1";
const errors = [];

for (const rel of [
  "testdata/osr/cpf3-fluidity-field-100-signoff-fixture.json",
  "scripts/mac-explorer-cpf3-field-100-signoff.sh",
  "scripts/verify-shell-cursor-operator-matrix.mjs",
  "docs/MAC_EXPLORER_OPERATIONS.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/osr/cpf3-fluidity-field-100-signoff-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push(`fixture contract expected ${contract}`);
}

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!fs.existsSync(path.join(root, "scripts/verify-parity-faz-operator-sequence.mjs"))) {
  errors.push("missing verify-parity-faz-operator-sequence.mjs");
}
if (!plan.includes("mac-explorer-cpf3-field-100-signoff.sh")) {
  errors.push("CPF3_FLUIDITY_100.md: field signoff script");
}
if (!plan.includes("cpf3-fluidity-saha-measure-v1")) {
  errors.push("CPF3_FLUIDITY_100.md: saha measure protocol");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("verify-cpf3-field-100-signoff.mjs")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf3 field signoff verify");
}
if (!ops.includes("cpf3-fluidity-saha-measure-v1")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: cpf3 saha measure protocol");
}

if (errors.length) {
  console.error("verify-cpf3-field-100-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-shell-cursor-operator-matrix.mjs", {
  cwd: root,
  stdio: "inherit",
});
execSync("node scripts/verify-cpf3-fluidity-100-program-complete.mjs", {
  cwd: root,
  stdio: "inherit",
});

console.log(`verify-cpf3-field-100-signoff: ok (${contract})`);