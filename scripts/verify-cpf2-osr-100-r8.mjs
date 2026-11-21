#!/usr/bin/env node
/** CPF-2 OSR %100 — R-8 Linux wired e2e. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r8.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r8 verify");
}
if (!plan.includes("cpf2-osr-linux-wired-v1")) {
  errors.push("CPF2_OSR_GPU_100.md: linux wired contract");
}

for (const rel of [
  "scripts/osr-linux-wired-mock-smoke.mjs",
  "scripts/mac-explorer-osr-linux-wired-smoke.sh",
  "scripts/run-osr-e2e-wired-smoke.sh",
  "testdata/osr/cpf2-osr-linux-wired-fixture.json",
  "docs/OSR_HARDWARE_MATRIX.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const wired = fs.readFileSync(path.join(root, "scripts/run-osr-e2e-wired-smoke.sh"), "utf8");
if (!wired.includes("cef_scm_wgpu_e2e_wired") || !wired.includes("osr_production")) {
  errors.push("run-osr-e2e-wired-smoke: core tests");
}

const r7 = fs.readFileSync(path.join(root, "scripts/verify-cpf2-osr-100-r7.mjs"), "utf8");
if (!r7.includes("run-osr-windows-beta-smoke")) {
  errors.push("r7 cross: windows beta");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-linux-wired-fixture.json"), "utf8"),
);
if (fx.wired_script !== "run-osr-e2e-wired-smoke.sh") {
  errors.push("fixture: wired_script");
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r8: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/osr-linux-wired-mock-smoke.mjs", { cwd: root, stdio: "pipe" });
} catch (e) {
  console.error("verify-cpf2-osr-100-r8: FAIL — mock smoke");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf2-osr-100-r8: ok");