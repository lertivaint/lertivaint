#!/usr/bin/env node
/** CPF-8 DT-6 — saha %100 signoff zinciri kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt6-chain-v1";
const dt6Rel = "scripts/mac-explorer-cpf8-dt6-field-100-chain.sh";
const signoffContract = "cpf8-devtools-field-100-signoff-v1";
const errors = [];

if (!fs.existsSync(path.join(root, dt6Rel))) {
  errors.push(`missing ${dt6Rel}`);
} else {
  const sh = fs.readFileSync(path.join(root, dt6Rel), "utf8");
  if (!sh.includes(contract)) {
    errors.push(`${dt6Rel}: missing contract ${contract}`);
  }
  for (const needle of [
    "verify-cpf8-devtools-dt2-chain.mjs",
    "verify-cpf8-devtools-dt3-chain.mjs",
    "verify-cpf8-devtools-dt4-chain.mjs",
    "verify-cpf8-devtools-dt5-chain.mjs",
    "verify-cpf8-devtools-dt6-field-100-signoff.mjs",
    "mac-explorer-cpf8-devtools-field-100-signoff.sh",
    "CPF8_FIELD_MACOS_DAILY_MIN_PERCENT",
  ]) {
    if (!sh.includes(needle)) {
      errors.push(`${dt6Rel}: missing ${needle}`);
    }
  }
}

const plan = path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md");
if (fs.existsSync(plan)) {
  const text = fs.readFileSync(plan, "utf8");
  if (!text.includes(contract)) {
    errors.push(`CPF8_DEVTOOLS_FIELD_100_PLAN.md: missing ${contract}`);
  }
  if (!text.includes(signoffContract)) {
    errors.push(`CPF8_DEVTOOLS_FIELD_100_PLAN.md: missing ${signoffContract}`);
  }
  if (!text.includes(dt6Rel.replace("scripts/", ""))) {
    errors.push("CPF8_DEVTOOLS_FIELD_100_PLAN.md: DT-6 chain script missing");
  }
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (fs.existsSync(ops)) {
  const text = fs.readFileSync(ops, "utf8");
  if (!text.includes(dt6Rel.replace("scripts/", ""))) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: DT-6 chain script missing");
  }
}

const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!chrome.includes("dt6=")) {
  errors.push("shell-chrome.js: devtools-technical dt6 bit missing");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt6-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf8-devtools-dt6-chain: ok (${contract})`);