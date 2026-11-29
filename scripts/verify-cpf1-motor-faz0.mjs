#!/usr/bin/env node
/** CPF-1 motor Faz 0 — CPF-0 ship önkoşul repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf1-motor-faz0-v1";
const fieldCheckOnly = process.env.LERTIVAINT_CPF1_FAZ0_FIELD_CHECK === "1";
const errors = [];

const fixturePath = path.join(root, "testdata/cef/cpf1-motor-faz0-fixture.json");
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== contract) errors.push("cpf1-motor-faz0 fixture contract");

const fieldSh = path.join(root, "scripts/mac-explorer-cpf1-motor-faz0-field.sh");
if (!fs.existsSync(fieldSh)) errors.push("missing cpf1 motor faz0 field script");
else {
  const sh = fs.readFileSync(fieldSh, "utf8");
  for (const needle of [contract, "BEGIN_AGENT_CPF1_FAZ0_REPORT", "--check", "--stamp"]) {
    if (!sh.includes(needle)) errors.push(`faz0 field missing ${needle}`);
  }
}

for (const rel of fixture.motor_scripts ?? []) {
  if (!fs.existsSync(path.join(root, "scripts", rel))) {
    errors.push(`missing motor script ${rel}`);
  }
}

const plan = path.join(root, "docs/CPF1_CEF_MOTOR_100.md");
if (!fs.readFileSync(plan, "utf8").includes("mac-explorer-cpf1-motor-faz0-field")) {
  errors.push("CPF1_CEF_MOTOR_100.md: faz0 field gate");
}

if (!fieldCheckOnly) {
  const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
  if (!fs.readFileSync(ops, "utf8").includes("cpf1-motor-faz0-field")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: cpf1 motor faz0");
  }
} else {
  console.log("verify-cpf1-motor-faz0: field-check (skip ops pins)");
}

if (errors.length) {
  console.error("verify-cpf1-motor-faz0: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

const repoVerifies = fieldCheckOnly
  ? ["verify-cpf0-ship-lock.mjs"]
  : fixture.repo_verifies;
for (const rel of repoVerifies) {
  execSync(`node scripts/${rel}`, { cwd: root, stdio: "inherit" });
}

console.log(`verify-cpf1-motor-faz0: ok (${contract})`);