#!/usr/bin/env node
/** CPF-3 akıcılık %100 — R-4 rakip rubriği + baseline telemetri. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("verify-cpf3-fluidity-100-r4.mjs")) {
  errors.push("CPF3_FLUIDITY_100.md: r4 verify");
}
if (!plan.includes("mac-explorer-osr-fluidity-competitor-baseline-smoke.sh")) {
  errors.push("CPF3_FLUIDITY_100.md: baseline smoke shell");
}

for (const rel of [
  "testdata/osr/cpf3-fluidity-competitor-rubric-v1.json",
  "scripts/verify-cpf3-fluidity-competitor-rubric.mjs",
  "scripts/osr-fluidity-competitor-baseline-mock-smoke.mjs",
  "scripts/verify-cpf3-fluidity-100-r0.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const competitor = fs.readFileSync(
  path.join(root, "docs/COMPETITOR_UX_100_PHASED_PLAN.md"),
  "utf8",
);
if (!competitor.includes("verify-cpf3-fluidity-100-r4.mjs")) {
  errors.push("COMPETITOR_UX: cpf3 r4 verify ref");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-100-r4: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

for (const cmd of [
  "node scripts/verify-cpf3-fluidity-100-r0.mjs",
  "node scripts/verify-cpf3-fluidity-competitor-rubric.mjs",
  "node scripts/osr-fluidity-competitor-baseline-mock-smoke.mjs",
]) {
  console.log(`verify-cpf3-fluidity-100-r4: → ${cmd}`);
  try {
    execSync(cmd, { cwd: root, stdio: "inherit" });
  } catch {
    console.error(`verify-cpf3-fluidity-100-r4: FAIL — ${cmd}`);
    process.exit(1);
  }
}

console.log("verify-cpf3-fluidity-100-r4: ok");