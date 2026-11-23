#!/usr/bin/env node
/** CPF-8 DT-1 — tek komut DevTools saha zinciri kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-devtools-dt1-chain-v1";
const errors = [];
const dt1Rel = "scripts/mac-explorer-cpf8-dt1-devtools-chain.sh";
const dt1Path = path.join(root, dt1Rel);

if (!fs.existsSync(dt1Path)) {
  errors.push(`missing ${dt1Rel}`);
} else {
  const sh = fs.readFileSync(dt1Path, "utf8");
  if (!sh.includes(contract)) {
    errors.push(`${dt1Rel}: missing contract ${contract}`);
  }
  if (!sh.includes("verify-cpf8-devtools.mjs")) {
    errors.push(`${dt1Rel}: must invoke verify-cpf8-devtools.mjs`);
  }
  if (!sh.includes("mac-explorer-cpf8-intel-field-signoff-smoke.sh")) {
    errors.push(`${dt1Rel}: must reference mac-explorer-cpf8-intel-field-signoff-smoke.sh`);
  }
}

const plan = path.join(root, "docs/CPF8_DEVTOOLS_FIELD_100_PLAN.md");
if (fs.existsSync(plan)) {
  const text = fs.readFileSync(plan, "utf8");
  if (!text.includes(contract)) {
    errors.push(`CPF8_DEVTOOLS_FIELD_100_PLAN.md: missing ${contract}`);
  }
  if (!text.includes(dt1Rel.replace("scripts/", ""))) {
    errors.push("CPF8_DEVTOOLS_FIELD_100_PLAN.md: DT-1 operator script missing");
  }
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (fs.existsSync(ops)) {
  const text = fs.readFileSync(ops, "utf8");
  if (!text.includes(dt1Rel.replace("scripts/", ""))) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: DT-1 chain script missing");
  }
}

const html = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/index.html"), "utf8");
const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!html.includes("shell-developer-hub-export-devtools")) {
  errors.push("index.html: developer hub devtools export button");
}
if (!chrome.includes("shell_export_devtools_parity_status_json")) {
  errors.push("shell-chrome.js: devtools parity export");
}

if (errors.length) {
  console.error("verify-cpf8-devtools-dt1-chain: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-cpf8-devtools-dt1-chain: ok (${contract})`);