#!/usr/bin/env node
/** CPF-1 motor %100 — R-8 Windows CEF parity. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF1_CEF_MOTOR_100.md"), "utf8");
if (!plan.includes("verify-cpf1-cef-motor-100-r8.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: r8 verify missing");
}

const matrix = fs.readFileSync(path.join(root, "docs/CEF_BINARY_MATRIX.md"), "utf8");
if (!matrix.includes("Win x64") || !matrix.includes("run-cef-windows-native-smoke.sh")) {
  errors.push("CEF_BINARY_MATRIX.md: Win x64 + windows smoke");
}

for (const rel of [
  "scripts/run-cef-windows-native-smoke.sh",
  "scripts/cef-motor-windows-golden-smoke.mjs",
  "scripts/verify-product-finish-pf03-cef-platforms.mjs",
  "testdata/cef/cpf1-motor-windows-golden-fixture.json",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const winSh = fs.readFileSync(
  path.join(root, "scripts/run-cef-windows-native-smoke.sh"),
  "utf8",
);
if (!winSh.includes("run-cef-production-smoke.sh")) {
  errors.push("run-cef-windows-native-smoke: B3 mock");
}

const golden = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/cef/cpf1-motor-windows-golden-fixture.json"),
    "utf8",
  ),
);
if (golden.min_urls < 10) {
  errors.push("windows golden fixture: min_urls");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r8: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/cef-motor-windows-golden-smoke.mjs", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf1-cef-motor-100-r8: FAIL — cef-motor-windows-golden-smoke");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf1-cef-motor-100-r8: ok");