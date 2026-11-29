#!/usr/bin/env node
/** Madde 3 — CPF-3 fluidity truth (Faz 4 + rubric + signoff repo). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-madde3-fluidity-truth-100-v1";
const fieldCheckOnly = process.env.LERTIVAINT_MADDE3_FIELD_CHECK === "1";
const errors = [];

const fixturePath = path.join(
  root,
  "testdata/osr/mac-explorer-madde3-fluidity-truth-100-fixture.json",
);
if (!fs.existsSync(fixturePath)) {
  errors.push("missing madde3 fixture");
} else {
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (fixture.contract !== contract) errors.push("madde3 fixture contract");
}

const fieldSh = path.join(root, "scripts/mac-explorer-madde3-fluidity-truth-100-field.sh");
if (!fs.existsSync(fieldSh)) {
  errors.push("missing mac-explorer-madde3-fluidity-truth-100-field.sh");
} else {
  const sh = fs.readFileSync(fieldSh, "utf8");
  for (const needle of [contract, "BEGIN_AGENT_MADDE3_REPORT", "--check", "--stamp"]) {
    if (!sh.includes(needle)) errors.push(`madde3 field script missing ${needle}`);
  }
}

const gapDoc = path.join(root, "docs/MAC_EXPLORER_INTEL_GAP_100.md");
if (!fs.existsSync(gapDoc)) {
  errors.push("missing MAC_EXPLORER_INTEL_GAP_100.md");
} else if (!fs.readFileSync(gapDoc, "utf8").includes("Madde 3")) {
  errors.push("MAC_EXPLORER_INTEL_GAP_100.md: Madde 3 section");
}

const paste = path.join(root, "scripts/mac-explorer-intel-paste-report.sh");
if (!fieldCheckOnly) {
  const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
  if (!fs.readFileSync(ops, "utf8").includes("madde3-fluidity-truth-100")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: Madde 3 gate");
  }
  const pasteBody = fs.readFileSync(paste, "utf8");
  if (!pasteBody.includes("fused_hz_estimate") || !pasteBody.includes("cpf3-fluidity-status-last.json")) {
    errors.push("intel paste: CPF-3 unified Hz line");
  }
} else {
  console.log("verify-mac-explorer-madde3-fluidity-truth-100: field-check (skip ops/paste repo pins)");
}

if (errors.length) {
  console.error("verify-mac-explorer-madde3-fluidity-truth-100: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
for (const rel of fixture.repo_verifies) {
  const p = path.join(root, "scripts", rel);
  if (!fs.existsSync(p)) {
    console.error(`verify-mac-explorer-madde3-fluidity-truth-100: missing ${rel}`);
    process.exit(1);
  }
  execSync(`node scripts/${rel}`, { cwd: root, stdio: "inherit" });
}

console.log(`verify-mac-explorer-madde3-fluidity-truth-100: ok (${contract})`);