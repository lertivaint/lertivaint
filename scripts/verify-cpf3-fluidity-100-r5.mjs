#!/usr/bin/env node
/** CPF-3 akıcılık %100 — R-5 Intel Hz katmanları + SPA scroll golden. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("mac-explorer-osr-spa-scroll-golden-smoke.sh")) {
  errors.push("CPF3_FLUIDITY_100.md: spa scroll golden smoke");
}

for (const rel of [
  "testdata/osr/cpf3-fluidity-intel-felt-tier-v1.json",
  "scripts/verify-cpf3-fluidity-100-r4.mjs",
  "scripts/verify-cpf3-fluidity-intel-felt-tier.mjs",
  "scripts/osr-fluidity-spa-scroll-golden-mock-smoke.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) errors.push(`missing ${rel}`);
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-100-r5: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

for (const cmd of [
  "node scripts/verify-cpf3-fluidity-100-r4.mjs",
  "node scripts/verify-cpf3-fluidity-intel-felt-tier.mjs",
  "node scripts/verify-shell-fluidity-diag-surface.mjs",
  "node scripts/osr-fluidity-spa-scroll-golden-mock-smoke.mjs",
]) {
  console.log(`verify-cpf3-fluidity-100-r5: → ${cmd}`);
  try {
    execSync(cmd, { cwd: root, stdio: "inherit" });
  } catch {
    console.error(`verify-cpf3-fluidity-100-r5: FAIL — ${cmd}`);
    process.exit(1);
  }
}

console.log("verify-cpf3-fluidity-100-r5: ok");