#!/usr/bin/env node
/** CPF-2 OSR %100 — R-1 viewport view coalesce. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];
const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r1.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r1 verify");
}

for (const needle of ["verify-cpf2-osr-view-coalesce", "OSR_VIEWPORT_SYNC_MS"]) {
  if (!plan.includes(needle) && needle.startsWith("verify")) {
    if (!fs.existsSync(path.join(root, "scripts/verify-cpf2-osr-view-coalesce.mjs"))) {
      errors.push("missing verify-cpf2-osr-view-coalesce.mjs");
    }
  }
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
for (const n of ["OSR_VIEWPORT_QUANTUM", "quantizeOsrDim", "OSR_VIEWPORT_SYNC_MS"]) {
  if (!mainJs.includes(n)) errors.push(`main.js: ${n}`);
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r1: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-cpf2-osr-view-coalesce.mjs", { cwd: root, stdio: "inherit" });
console.log("verify-cpf2-osr-100-r1: ok");