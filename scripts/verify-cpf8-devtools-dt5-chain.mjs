#!/usr/bin/env node
/** CPF-8 DT-5 — strict üretim kapısı saha zinciri kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt5-chain-v1";
const dt5Rel = "scripts/mac-explorer-cpf8-dt5-production-gate-chain.sh";
const errors = [];

if (!fs.existsSync(path.join(root, dt5Rel))) {
  errors.push(`missing ${dt5Rel}`);
} else {
  const sh = fs.readFileSync(path.join(root, dt5Rel), "utf8");
  if (!sh.includes(contract)) {
    errors.push(`${dt5Rel}: missing contract ${contract}`);
  }
  if (!sh.includes("verify-cpf8-devtools-dt5-production-gate.mjs")) {
    errors.push(`${dt5Rel}: must invoke verify-cpf8-devtools-dt5-production-gate.mjs`);
  }
  if (!sh.includes("CPF8_PRODUCTION_GATE_FIELD_FULL")) {
    errors.push(`${dt5Rel}: must set CPF8_PRODUCTION_GATE_FIELD_FULL for mac smoke`);
  }
  if (!sh.includes("mac-explorer-cpf8-production-gate-field-smoke.sh")) {
    errors.push(`${dt5Rel}: must reference mac-explorer-cpf8-production-gate-field-smoke.sh`);
  }
  if (!sh.includes("LERTIVAINT_DEVTOOLS_STRICT")) {
    errors.push(`${dt5Rel}: must document LERTIVAINT_DEVTOOLS_STRICT for field`);
  }
}

const plan = path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md");
if (fs.existsSync(plan)) {
  const text = fs.readFileSync(plan, "utf8");
  if (!text.includes(contract)) {
    errors.push(`CPF8_DEVTOOLS_FIELD_100_PLAN.md: missing ${contract}`);
  }
  if (!text.includes(dt5Rel.replace("scripts/", ""))) {
    errors.push("CPF8_DEVTOOLS_FIELD_100_PLAN.md: DT-5 operator script missing");
  }
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (fs.existsSync(ops)) {
  const text = fs.readFileSync(ops, "utf8");
  if (!text.includes(dt5Rel.replace("scripts/", ""))) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: DT-5 chain script missing");
  }
}

const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!chrome.includes("dt5=")) {
  errors.push("shell-chrome.js: devtools-technical dt5 bit missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt5-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf8-devtools-dt5-chain: ok (${contract})`);