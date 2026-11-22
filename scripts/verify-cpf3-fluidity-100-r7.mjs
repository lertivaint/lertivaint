#!/usr/bin/env node
/** CPF-3 akıcılık %100 — R-7 OSR + compositor-live fused Hz. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("verify-cpf3-fluidity-100-r7.mjs")) {
  errors.push("CPF3_FLUIDITY_100.md: r7 verify");
}
if (!plan.includes("cpf3-fluidity-osr-compositor-fusion-v1")) {
  errors.push("CPF3_FLUIDITY_100.md: fusion contract");
}

for (const rel of [
  "testdata/osr/cpf3-fluidity-osr-compositor-fusion-v1.json",
  "scripts/verify-cpf3-fluidity-100-r6.mjs",
  "scripts/verify-cpf3-fluidity-osr-compositor-fusion.mjs",
  "scripts/osr-fluidity-fusion-mock-smoke.mjs",
  "scripts/mac-explorer-osr-fluidity-fusion-smoke.sh",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const competitor = fs.readFileSync(
  path.join(root, "docs/COMPETITOR_UX_100_PHASED_PLAN.md"),
  "utf8",
);
if (!competitor.includes("verify-cpf3-fluidity-100-r7.mjs")) {
  errors.push("COMPETITOR_UX: cpf3 r7 verify ref");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-100-r7: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

for (const cmd of [
  "node scripts/verify-cpf3-fluidity-100-r6.mjs",
  "node scripts/osr-fluidity-fusion-mock-smoke.mjs",
]) {
  console.log(`verify-cpf3-fluidity-100-r7: → ${cmd}`);
  try {
    execSync(cmd, { cwd: root, stdio: "inherit" });
  } catch {
    console.error(`verify-cpf3-fluidity-100-r7: FAIL — ${cmd}`);
    process.exit(1);
  }
}

console.log("verify-cpf3-fluidity-100-r7: ok");