#!/usr/bin/env node
/** Faz 0 — field baseline script + operasyon doc. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-field-baseline-v1";
const errors = [];

const script = path.join(root, "scripts/mac-explorer-field-baseline.sh");
if (!fs.existsSync(script)) {
  errors.push("missing mac-explorer-field-baseline.sh");
} else {
  const body = fs.readFileSync(script, "utf8");
  if (!body.includes(contract)) {
    errors.push(`baseline script missing ${contract}`);
  }
  if (!body.includes("BEGIN_AGENT_BASELINE_REPORT")) {
    errors.push("baseline script missing paste markers");
  }
  if (!body.includes("read-shell-ui-cache-query.mjs")) {
    errors.push("baseline must use read-shell-ui-cache-query");
  }
  if (!body.includes("mac-faz4-cpf3-fluidity-field.ok")) {
    errors.push("baseline should list faz4 fluidity stamp");
  }
  if (!body.includes("Faz 4 CPF-3 Hz: TAMAM")) {
    errors.push("baseline should report faz4 pass when stamp present");
  }
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (!fs.existsSync(ops)) {
  errors.push("MAC_EXPLORER_OPERATIONS.md missing");
} else {
  const text = fs.readFileSync(ops, "utf8");
  if (!text.includes("mac-explorer-field-baseline.sh")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: Faz 0 baseline");
  }
  if (!text.includes("read-shell-ui-cache-query.mjs")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: dynamic wave");
  }
}

const paste = path.join(root, "scripts/mac-explorer-intel-paste-report.sh");
if (fs.existsSync(paste)) {
  const p = fs.readFileSync(paste, "utf8");
  if (!p.includes("mac-explorer-field-baseline")) {
    errors.push("intel-paste-report should mention field-baseline (Faz 0)");
  }
}

if (errors.length) {
  console.error("verify-mac-explorer-field-baseline: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-explorer-field-baseline: ok (${contract})`);