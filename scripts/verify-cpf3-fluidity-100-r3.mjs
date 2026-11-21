#!/usr/bin/env node
/** CPF-3 akıcılık %100 — R-3 arm64 compositor present Hz. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("verify-cpf3-fluidity-100-r3.mjs")) {
  errors.push("CPF3_FLUIDITY_100.md: r3 verify");
}
if (!plan.includes("cpf3-fluidity-arm64-present-v1")) {
  errors.push("CPF3_FLUIDITY_100.md: arm64 present contract");
}

for (const rel of [
  "scripts/verify-cpf3-fluidity-arm64-present.mjs",
  "scripts/osr-fluidity-arm64-present-mock-smoke.mjs",
  "testdata/osr/cpf3-fluidity-arm64-present-fixture.json",
  "scripts/verify-cpf3-fluidity-100-r2.mjs",
  "scripts/mac-explorer-osr-arm64-fluidity-present-smoke.sh",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const competitor = fs.readFileSync(
  path.join(root, "docs/COMPETITOR_UX_100_PHASED_PLAN.md"),
  "utf8",
);
if (!competitor.includes("verify-cpf3-fluidity-100-r3.mjs")) {
  errors.push("COMPETITOR_UX: cpf3 r3 verify ref");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-100-r3: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

for (const cmd of [
  "node scripts/verify-cpf3-fluidity-100-r2.mjs",
  "node scripts/osr-fluidity-arm64-present-mock-smoke.mjs",
]) {
  console.log(`verify-cpf3-fluidity-100-r3: → ${cmd}`);
  try {
    execSync(cmd, { cwd: root, stdio: "inherit" });
  } catch {
    console.error(`verify-cpf3-fluidity-100-r3: FAIL — ${cmd}`);
    process.exit(1);
  }
}

console.log("verify-cpf3-fluidity-100-r3: ok");