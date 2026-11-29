#!/usr/bin/env node
/** Madde 2 — asenkron yarış / P0 repo kapısı (deferred + mutex + IPC recovery + Faz 2). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-madde2-tab-race-100-v1";
const fieldCheckOnly = process.env.LERTIVAINT_MADDE2_FIELD_CHECK === "1";
const errors = [];

const fixturePath = path.join(
  root,
  "testdata/osr/mac-explorer-madde2-tab-race-100-fixture.json",
);
if (!fs.existsSync(fixturePath)) {
  errors.push("missing madde2 fixture");
} else {
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (fixture.contract !== contract) errors.push("madde2 fixture contract");
  if (!Array.isArray(fixture.repo_verifies) || fixture.repo_verifies.length < 4) {
    errors.push("madde2 fixture repo_verifies");
  }
}

const fieldSh = path.join(root, "scripts/mac-explorer-madde2-tab-race-100-field.sh");
if (!fs.existsSync(fieldSh)) {
  errors.push("missing mac-explorer-madde2-tab-race-100-field.sh");
} else {
  const sh = fs.readFileSync(fieldSh, "utf8");
  for (const needle of [contract, "BEGIN_AGENT_MADDE2_REPORT", "--check", "--stamp"]) {
    if (!sh.includes(needle)) errors.push(`madde2 field script missing ${needle}`);
  }
}

const gapDoc = path.join(root, "docs/MAC_EXPLORER_INTEL_GAP_100.md");
if (!fs.existsSync(gapDoc)) {
  errors.push("missing docs/MAC_EXPLORER_INTEL_GAP_100.md");
} else if (!fs.readFileSync(gapDoc, "utf8").includes("Madde 2")) {
  errors.push("MAC_EXPLORER_INTEL_GAP_100.md: Madde 2 section");
}

if (!fieldCheckOnly) {
  const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
  if (!fs.readFileSync(ops, "utf8").includes("madde2-tab-race-100")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: Madde 2 gate");
  }

  const madde1Sh = path.join(root, "scripts/mac-explorer-madde1-three-layer-100-field.sh");
  if (!fs.existsSync(madde1Sh)) {
    errors.push("Madde 2 prerequisite: madde1 field script");
  }
} else {
  console.log("verify-mac-explorer-madde2-tab-race-100: field-check (skip ops/madde1 repo pins)");
}

if (errors.length) {
  console.error("verify-mac-explorer-madde2-tab-race-100: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
const seen = new Set();
for (const rel of fixture.repo_verifies) {
  if (seen.has(rel)) continue;
  seen.add(rel);
  const p = path.join(root, "scripts", rel);
  if (!fs.existsSync(p)) {
    console.error(`verify-mac-explorer-madde2-tab-race-100: missing ${rel}`);
    process.exit(1);
  }
  execSync(`node scripts/${rel}`, { cwd: root, stdio: "inherit" });
}

console.log(`verify-mac-explorer-madde2-tab-race-100: ok (${contract})`);