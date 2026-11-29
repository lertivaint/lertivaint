#!/usr/bin/env node
/** Madde 1 — üç katman repo kapısı (P0–P22 zinciri + Faz 2 protokol). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-madde1-three-layer-100-v1";
const fieldCheckOnly = process.env.LERTIVAINT_MADDE1_FIELD_CHECK === "1";
const errors = [];

const fixturePath = path.join(
  root,
  "testdata/osr/mac-explorer-madde1-three-layer-100-fixture.json",
);
if (!fs.existsSync(fixturePath)) {
  errors.push("missing madde1 fixture");
} else {
  const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
  if (fixture.contract !== contract) errors.push("madde1 fixture contract");
  if (!Array.isArray(fixture.repo_verifies) || fixture.repo_verifies.length < 10) {
    errors.push("madde1 fixture repo_verifies");
  }
}

const fieldSh = path.join(root, "scripts/mac-explorer-madde1-three-layer-100-field.sh");
if (!fs.existsSync(fieldSh)) {
  errors.push("missing mac-explorer-madde1-three-layer-100-field.sh");
} else {
  const sh = fs.readFileSync(fieldSh, "utf8");
  for (const needle of [contract, "BEGIN_AGENT_MADDE1_REPORT", "--check", "--stamp"]) {
    if (!sh.includes(needle)) errors.push(`madde1 field script missing ${needle}`);
  }
}

const gapDoc = path.join(root, "docs/MAC_EXPLORER_INTEL_GAP_100.md");
if (!fs.existsSync(gapDoc)) {
  errors.push("missing docs/MAC_EXPLORER_INTEL_GAP_100.md");
} else if (!fs.readFileSync(gapDoc, "utf8").includes("Madde 1")) {
  errors.push("MAC_EXPLORER_INTEL_GAP_100.md: Madde 1 section");
}

if (!fieldCheckOnly) {
  const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
  if (!fs.readFileSync(ops, "utf8").includes("madde1-three-layer-100")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: Madde 1 gate");
  }

  const faz2Fixture = path.join(root, "testdata/osr/mac-explorer-faz2-tab-race-fixture.json");
  const faz2 = JSON.parse(fs.readFileSync(faz2Fixture, "utf8"));
  const s8 = faz2.scenarios?.find((s) => s.id === "S8");
  if (!s8) {
    errors.push("faz2 fixture: missing S8 multi-window scenario (Madde 1)");
  }
} else {
  console.log("verify-mac-explorer-madde1-three-layer-100: field-check (skip ops/S8 repo pins)");
}

if (errors.length) {
  console.error("verify-mac-explorer-madde1-three-layer-100: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
for (const rel of fixture.repo_verifies) {
  const p = path.join(root, "scripts", rel);
  if (!fs.existsSync(p)) {
    console.error(`verify-mac-explorer-madde1-three-layer-100: missing ${rel}`);
    process.exit(1);
  }
  execSync(`node scripts/${rel}`, { cwd: root, stdio: "inherit" });
}

console.log(`verify-mac-explorer-madde1-three-layer-100: ok (${contract})`);