#!/usr/bin/env node
/** CPF-2 OSR %100 — R-9 üç platform roster. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r9.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r9 verify");
}
if (!plan.includes("cpf2-osr-platform-roster-v1")) {
  errors.push("CPF2_OSR_GPU_100.md: platform roster contract");
}

for (const rel of [
  "scripts/osr-platform-roster-mock-smoke.mjs",
  "scripts/mac-explorer-osr-platform-roster-smoke.sh",
  "scripts/verify-product-finish-pf04-osr-platforms.mjs",
  "testdata/osr/cpf2-osr-platform-roster-fixture.json",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const pf04 = fs.readFileSync(
  path.join(root, "scripts/verify-product-finish-pf04-osr-platforms.mjs"),
  "utf8",
);
if (!pf04.includes("run-osr-e2e-wired-smoke.sh")) {
  errors.push("pf04: linux wired roster");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-platform-roster-fixture.json"), "utf8"),
);
if (fx.platforms.length !== 3 || !fx.cpf2_waves_through_r8) {
  errors.push("fixture: platforms");
}

for (const script of [
  "verify-cpf2-osr-100-r7.mjs",
  "verify-cpf2-osr-100-r8.mjs",
]) {
  if (!fs.existsSync(path.join(root, "scripts", script))) {
    errors.push(`missing ${script}`);
  }
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r9: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/verify-cpf2-osr-100-r7.mjs", { cwd: root, stdio: "pipe" });
  execSync("node scripts/verify-cpf2-osr-100-r8.mjs", { cwd: root, stdio: "pipe" });
} catch (e) {
  console.error("verify-cpf2-osr-100-r9: FAIL — platform wave verify");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

try {
  execSync("node scripts/osr-platform-roster-mock-smoke.mjs", { cwd: root, stdio: "pipe" });
} catch (e) {
  console.error("verify-cpf2-osr-100-r9: FAIL — roster smoke");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf2-osr-100-r9: ok");