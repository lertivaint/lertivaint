#!/usr/bin/env node
/** CPF-3 akıcılık %100 — R-6 arm64 Chrome 60 Hz + Intel compositor waiver. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("verify-cpf3-fluidity-100-r6.mjs")) {
  errors.push("CPF3_FLUIDITY_100.md: r6 verify");
}
if (!plan.includes("cpf3-fluidity-arm64-chrome-60-v1")) {
  errors.push("CPF3_FLUIDITY_100.md: arm64 chrome contract");
}

for (const rel of [
  "testdata/osr/cpf3-fluidity-arm64-chrome-60-fixture.json",
  "testdata/osr/cpf3-fluidity-intel-field-r5-signoff-v1.json",
  "scripts/verify-cpf3-fluidity-100-r5.mjs",
  "scripts/verify-cpf3-fluidity-arm64-chrome-60.mjs",
  "scripts/verify-cpf3-fluidity-intel-arm64-waiver.mjs",
  "scripts/osr-fluidity-arm64-chrome-60-mock-smoke.mjs",
  "scripts/mac-explorer-osr-arm64-chrome-60-smoke.sh",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const competitor = fs.readFileSync(
  path.join(root, "docs/COMPETITOR_UX_100_PHASED_PLAN.md"),
  "utf8",
);
if (!competitor.includes("verify-cpf3-fluidity-100-r6.mjs")) {
  errors.push("COMPETITOR_UX: cpf3 r6 verify ref");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-100-r6: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

for (const cmd of [
  "node scripts/verify-cpf3-fluidity-100-r5.mjs",
  "node scripts/osr-fluidity-arm64-chrome-60-mock-smoke.mjs",
]) {
  console.log(`verify-cpf3-fluidity-100-r6: → ${cmd}`);
  try {
    execSync(cmd, { cwd: root, stdio: "inherit" });
  } catch {
    console.error(`verify-cpf3-fluidity-100-r6: FAIL — ${cmd}`);
    process.exit(1);
  }
}

console.log("verify-cpf3-fluidity-100-r6: ok");