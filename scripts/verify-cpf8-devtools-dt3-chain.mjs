#!/usr/bin/env node
/** CPF-8 DT-3 — E11 inspect fixture saha zinciri kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt3-chain-v1";
const dt3Rel = "scripts/mac-explorer-cpf8-dt3-e11-chain.sh";
const errors = [];

if (!fs.existsSync(path.join(root, dt3Rel))) {
  errors.push(`missing ${dt3Rel}`);
} else {
  const sh = fs.readFileSync(path.join(root, dt3Rel), "utf8");
  if (!sh.includes(contract)) {
    errors.push(`${dt3Rel}: missing contract ${contract}`);
  }
  if (!sh.includes("verify-cpf8-devtools-dt3-e11-production-gate.mjs")) {
    errors.push(`${dt3Rel}: must invoke verify-cpf8-devtools-dt3-e11-production-gate.mjs`);
  }
  if (!sh.includes("CPF8_E11_FIELD_INSPECT_FULL")) {
    errors.push(`${dt3Rel}: must set CPF8_E11_FIELD_INSPECT_FULL for mac smoke`);
  }
  if (!sh.includes("mac-explorer-cpf8-e11-field-smoke.sh")) {
    errors.push(`${dt3Rel}: must reference mac-explorer-cpf8-e11-field-smoke.sh`);
  }
}

const plan = path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md");
if (fs.existsSync(plan)) {
  const text = fs.readFileSync(plan, "utf8");
  if (!text.includes(contract)) {
    errors.push(`CPF8_DEVTOOLS_FIELD_100_PLAN.md: missing ${contract}`);
  }
  if (!text.includes(dt3Rel.replace("scripts/", ""))) {
    errors.push("CPF8_DEVTOOLS_FIELD_100_PLAN.md: DT-3 operator script missing");
  }
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (fs.existsSync(ops)) {
  const text = fs.readFileSync(ops, "utf8");
  if (!text.includes(dt3Rel.replace("scripts/", ""))) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: DT-3 chain script missing");
  }
}

const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!chrome.includes("e11=")) {
  errors.push("shell-chrome.js: devtools-technical e11 bit missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt3-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf8-devtools-dt3-chain: ok (${contract})`);