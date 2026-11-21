#!/usr/bin/env node
/** CPF-3 akıcılık %100 — R-0 Hz + jank smoke. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF3_FLUIDITY_100.md"), "utf8");
if (!plan.includes("verify-cpf3-fluidity-100-r0.mjs")) {
  errors.push("CPF3_FLUIDITY_100.md: r0 verify");
}
if (!plan.includes("cpf3-fluidity-hz-jank-v1")) {
  errors.push("CPF3_FLUIDITY_100.md: hz jank contract");
}

for (const rel of [
  "scripts/osr-fluidity-hz-jank-mock-smoke.mjs",
  "scripts/mac-explorer-osr-fluidity-hz-jank-smoke.sh",
  "scripts/bundled-fluidity-paint-tick-assert.mjs",
  "scripts/verify-osr-intel-fluidity-budget.mjs",
  "testdata/osr/cpf3-fluidity-hz-jank-fixture.json",
  "scripts/verify-cpf3-fluidity-budget.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const cpf2 = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!cpf2.includes("verify-cpf2-osr-100-program-complete.mjs")) {
  errors.push("CPF2: program-complete dep");
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("OSR_LIVE_ACTIVE_MS = 16")) {
  errors.push("main.js: OSR_LIVE_ACTIVE_MS");
}

const competitor = fs.readFileSync(
  path.join(root, "docs/COMPETITOR_UX_100_PHASED_PLAN.md"),
  "utf8",
);
if (!competitor.includes("verify-osr-intel-fluidity-budget.mjs")) {
  errors.push("COMPETITOR_UX: intel fluidity verify ref");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-100-r0: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log("verify-cpf3-fluidity-100-r0: running sub-checks (stdout shown below)…");
if (process.platform === "darwin") {
  console.log(
    "verify-cpf3-fluidity-100-r0: first darwin run may compile explorer-desktop (several minutes); not hung.",
  );
}

for (const cmd of [
  "node scripts/verify-osr-intel-fluidity-budget.mjs",
  "node scripts/osr-fluidity-hz-jank-mock-smoke.mjs",
]) {
  console.log(`verify-cpf3-fluidity-100-r0: → ${cmd}`);
  try {
    execSync(cmd, { cwd: root, stdio: "inherit" });
  } catch {
    console.error(`verify-cpf3-fluidity-100-r0: FAIL — ${cmd}`);
    process.exit(1);
  }
}

console.log("verify-cpf3-fluidity-100-r0: ok");