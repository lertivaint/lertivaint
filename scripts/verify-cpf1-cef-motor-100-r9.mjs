#!/usr/bin/env node
/** CPF-1 motor %100 — R-9 Linux CEF parity. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF1_CEF_MOTOR_100.md"), "utf8");
if (!plan.includes("verify-cpf1-cef-motor-100-r9.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: r9 verify missing");
}

const matrix = fs.readFileSync(path.join(root, "docs/CEF_BINARY_MATRIX.md"), "utf8");
if (!matrix.includes("Linux x86_64")) {
  errors.push("CEF_BINARY_MATRIX.md: Linux x86_64");
}

const rustMatrix = fs.readFileSync(
  path.join(root, ".github/workflows/rust-matrix.yml"),
  "utf8",
);
if (!rustMatrix.includes("ubuntu")) {
  errors.push("rust-matrix.yml: linux CI");
}

for (const rel of [
  "scripts/run-cef-linux-native-smoke.sh",
  "scripts/cef-motor-linux-golden-smoke.mjs",
  "scripts/verify-b3-cef-linux-smoke.mjs",
  "testdata/cef/cpf1-motor-linux-golden-fixture.json",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const pf03 = fs.readFileSync(
  path.join(root, "scripts/verify-product-finish-pf03-cef-platforms.mjs"),
  "utf8",
);
if (!pf03.includes("Linux x86_64")) {
  errors.push("pf03: Linux platform row");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r9: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/cef-motor-linux-golden-smoke.mjs", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf1-cef-motor-100-r9: FAIL — cef-motor-linux-golden-smoke");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf1-cef-motor-100-r9: ok");