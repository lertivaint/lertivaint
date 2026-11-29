#!/usr/bin/env node
/** Madde 4 — dağıtım döngüsü repo kapısı (Faz 0 baseline + dalga pinleri). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-madde4-distribution-wave-100-v1";
const fieldCheckOnly = process.env.LERTIVAINT_MADDE4_FIELD_CHECK === "1";
const errors = [];

const fixturePath = path.join(
  root,
  "testdata/osr/mac-explorer-madde4-distribution-wave-100-fixture.json",
);
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== contract) errors.push("madde4 fixture contract");

const fieldSh = path.join(root, "scripts/mac-explorer-madde4-distribution-wave-100-field.sh");
if (!fs.existsSync(fieldSh)) errors.push("missing madde4 field script");
else {
  const sh = fs.readFileSync(fieldSh, "utf8");
  for (const needle of [contract, "BEGIN_AGENT_MADDE4_REPORT", "--check", "--stamp"]) {
    if (!sh.includes(needle)) errors.push(`madde4 field missing ${needle}`);
  }
}

for (const rel of fixture.distribution_scripts ?? []) {
  if (!fs.existsSync(path.join(root, "scripts", rel))) {
    errors.push(`missing distribution script ${rel}`);
  }
}

const gapDoc = path.join(root, "docs/MAC_EXPLORER_INTEL_GAP_100.md");
if (!fs.readFileSync(gapDoc, "utf8").includes("Madde 4")) {
  errors.push("MAC_EXPLORER_INTEL_GAP_100.md: Madde 4");
}

if (!fieldCheckOnly) {
  const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
  if (!fs.readFileSync(ops, "utf8").includes("madde4-distribution-wave-100")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: Madde 4 gate");
  }
} else {
  console.log("verify-mac-explorer-madde4-distribution-wave-100: field-check (skip ops pins)");
}

if (errors.length) {
  console.error("verify-mac-explorer-madde4-distribution-wave-100: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

for (const rel of fixture.repo_verifies) {
  execSync(`node scripts/${rel}`, { cwd: root, stdio: "inherit" });
}

console.log(`verify-mac-explorer-madde4-distribution-wave-100: ok (${contract})`);