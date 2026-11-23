#!/usr/bin/env node
/** CPF-8 DT-2 — B11 saha zinciri kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt2-chain-v1";
const dt2Rel = "scripts/mac-explorer-cpf8-dt2-b11-chain.sh";
const errors = [];

if (!fs.existsSync(path.join(root, dt2Rel))) {
  errors.push(`missing ${dt2Rel}`);
} else {
  const sh = fs.readFileSync(path.join(root, dt2Rel), "utf8");
  if (!sh.includes(contract)) {
    errors.push(`${dt2Rel}: missing contract ${contract}`);
  }
  if (!sh.includes("verify-cpf8-devtools-dt2-b11-production-gate.mjs")) {
    errors.push(`${dt2Rel}: must invoke verify-cpf8-devtools-dt2-b11-production-gate.mjs`);
  }
  if (!sh.includes("CPF8_B11_FIELD_PRODUCT_SMOKE")) {
    errors.push(`${dt2Rel}: must set CPF8_B11_FIELD_PRODUCT_SMOKE for mac smoke`);
  }
  if (!sh.includes("mac-explorer-cpf8-b11-field-smoke.sh")) {
    errors.push(`${dt2Rel}: must reference mac-explorer-cpf8-b11-field-smoke.sh`);
  }
}

const plan = path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md");
if (fs.existsSync(plan)) {
  const text = fs.readFileSync(plan, "utf8");
  if (!text.includes(contract)) {
    errors.push(`CPF8_DEVTOOLS_FIELD_100_PLAN.md: missing ${contract}`);
  }
  if (!text.includes(dt2Rel.replace("scripts/", ""))) {
    errors.push("CPF8_DEVTOOLS_FIELD_100_PLAN.md: DT-2 operator script missing");
  }
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (fs.existsSync(ops)) {
  const text = fs.readFileSync(ops, "utf8");
  if (!text.includes(dt2Rel.replace("scripts/", ""))) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: DT-2 chain script missing");
  }
}

const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!chrome.includes("b11=")) {
  errors.push("shell-chrome.js: devtools-technical b11 bit missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt2-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf8-devtools-dt2-chain: ok (${contract})`);