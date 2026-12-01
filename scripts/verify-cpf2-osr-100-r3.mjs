#!/usr/bin/env node
/** CPF-2 OSR %100 — R-3 DPR / viewport stres. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r3.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r3 verify");
}
if (!plan.includes("cpf2-osr-dpr-stress-v1")) {
  errors.push("CPF2_OSR_GPU_100.md: dpr stress contract");
}

for (const rel of [
  "scripts/osr-dpr-stress-mock-smoke.mjs",
  "scripts/mac-explorer-osr-dpr-stress-smoke.sh",
  "scripts/bundled-dpr-viewport-assert.mjs",
  "testdata/osr/cpf2-osr-dpr-stress-fixture.json",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("watchOsrDprChanges")) {
  errors.push("main.js: watchOsrDprChanges");
}
if (!mainJs.includes("cpf2-osr-dpr-stress-v1")) {
  errors.push("main.js: cpf2-osr-dpr-stress-v1 contract");
}
if (!mainJs.includes("markOsrDprStressViewportResync")) {
  errors.push("main.js: markOsrDprStressViewportResync");
}

const resChain = fs.readFileSync(
  path.join(root, "scripts/verify-explorer-osr-resolution-chain.mjs"),
  "utf8",
);
if (!resChain.includes("LERTIVAINT_SMOKE_ASSERT_OSR_DPR")) {
  errors.push("verify-explorer-osr-resolution-chain: DPR assert");
}

const p100 = fs.readFileSync(path.join(root, "docs/EXPLORER_OSR_COMPETITOR_PARITY.md"), "utf8");
if (!p100.includes("DPR single source")) {
  errors.push("EXPLORER_OSR_COMPETITOR_PARITY: DPR wave");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-dpr-stress-fixture.json"), "utf8"),
);
if (fx.scenarios.length < fx.min_scenarios) {
  errors.push("fixture: scenarios");
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r3: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/osr-dpr-stress-mock-smoke.mjs", { cwd: root, stdio: "pipe" });
} catch (e) {
  console.error("verify-cpf2-osr-100-r3: FAIL — mock smoke");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf2-osr-100-r3: ok");