#!/usr/bin/env node
/** Madde 5 — nav meta / cross-tab guard repo kapısı (#1354+ kısmi yama kapanışı). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-madde5-nav-meta-guard-100-v1";
const fieldCheckOnly = process.env.LERTIVAINT_MADDE5_FIELD_CHECK === "1";
const errors = [];

const fixturePath = path.join(
  root,
  "testdata/osr/mac-explorer-madde5-nav-meta-guard-100-fixture.json",
);
if (!fs.existsSync(fixturePath)) errors.push("missing madde5 fixture");
else if (JSON.parse(fs.readFileSync(fixturePath, "utf8")).contract !== contract) {
  errors.push("madde5 fixture contract");
}

const fieldSh = path.join(root, "scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh");
if (!fs.existsSync(fieldSh)) errors.push("missing madde5 field script");
else {
  const sh = fs.readFileSync(fieldSh, "utf8");
  for (const n of [contract, "BEGIN_AGENT_MADDE5_REPORT", "--check", "--stamp"]) {
    if (!sh.includes(n)) errors.push(`madde5 field missing ${n}`);
  }
}

const gap = path.join(root, "docs/MAC_EXPLORER_INTEL_GAP_100.md");
if (!fs.readFileSync(gap, "utf8").includes("Madde 5")) errors.push("gap doc Madde 5");

if (!fieldCheckOnly) {
  const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
  if (!fs.readFileSync(ops, "utf8").includes("madde5-nav-meta-guard-100")) {
    errors.push("MAC_EXPLORER_OPERATIONS.md: Madde 5 gate");
  }
} else {
  console.log("verify-mac-explorer-madde5-nav-meta-guard-100: field-check (skip ops pins)");
}

if (errors.length) {
  console.error("verify-mac-explorer-madde5-nav-meta-guard-100: FAIL");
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
    console.error(`verify-mac-explorer-madde5-nav-meta-guard-100: missing ${rel}`);
    process.exit(1);
  }
  execSync(`node scripts/${rel}`, { cwd: root, stdio: "inherit" });
}

console.log(`verify-mac-explorer-madde5-nav-meta-guard-100: ok (${contract})`);