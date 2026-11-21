#!/usr/bin/env node
/** CPF-2 OSR %100 — R-7 Windows OSR beta. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r7.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r7 verify");
}
if (!plan.includes("cpf2-osr-windows-beta-v1")) {
  errors.push("CPF2_OSR_GPU_100.md: windows beta contract");
}

for (const rel of [
  "scripts/osr-windows-beta-mock-smoke.mjs",
  "scripts/mac-explorer-osr-windows-beta-smoke.sh",
  "scripts/run-osr-windows-beta-smoke.sh",
  "crates/lertiva-core/src/osr_windows.rs",
  "testdata/osr/cpf2-osr-windows-beta-fixture.json",
  "docs/OSR_HARDWARE_MATRIX.md",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const pf04 = fs.readFileSync(
  path.join(root, "scripts/verify-product-finish-pf04-osr-platforms.mjs"),
  "utf8",
);
if (!pf04.includes("run-osr-windows-beta-smoke.sh")) {
  errors.push("verify-product-finish-pf04: windows beta");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-windows-beta-fixture.json"), "utf8"),
);
if (fx.hardware_matrix_row !== "R3w") {
  errors.push("fixture: R3w");
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r7: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/osr-windows-beta-mock-smoke.mjs", { cwd: root, stdio: "pipe" });
} catch (e) {
  console.error("verify-cpf2-osr-100-r7: FAIL — mock smoke");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf2-osr-100-r7: ok");