#!/usr/bin/env node
/** CPF-1 motor %100 — R-7 uzun oturum. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF1_CEF_MOTOR_100.md"), "utf8");
if (!plan.includes("verify-cpf1-cef-motor-100-r7.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: r7 verify missing");
}
if (!plan.includes("cef-motor-long-session-smoke.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: long session smoke");
}
if (!plan.includes("cef-motor-long-session.ok")) {
  errors.push("CPF1_CEF_MOTOR_100.md: stamp path");
}

const fixturePath = path.join(root, "testdata/cef/cpf1-motor-long-session-fixture.json");
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== "cpf1-motor-long-session-v1") {
  errors.push("cpf1-motor-long-session-fixture.json: contract");
}

for (const rel of [
  "scripts/cef-motor-long-session-smoke.mjs",
  "scripts/mac-explorer-cef-motor-long-session-smoke.sh",
  "scripts/mac-explorer-cef-motor-memory-soak-smoke.sh",
  "scripts/verify-cpf1-cef-motor-100-r6.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const longSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cef-motor-long-session-smoke.sh"),
  "utf8",
);
if (!longSh.includes("cpf1-motor-long-session-v1")) {
  errors.push("long-session smoke: contract stamp");
}
if (!longSh.includes("cef-motor-long-session.ok")) {
  errors.push("long-session smoke: stamp file");
}

const longCi = fs.readFileSync(
  path.join(root, "scripts/cef-motor-long-session-smoke.mjs"),
  "utf8",
);
if (!longCi.includes("cpf1MotorHelperBudgetOk")) {
  errors.push("cef-motor-long-session-smoke.mjs: helper budget");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("mac-explorer-cef-motor-long-session-smoke.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: R-7 long session");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r7: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/cef-motor-long-session-smoke.mjs", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf1-cef-motor-100-r7: FAIL — cef-motor-long-session-smoke.mjs");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf1-cef-motor-100-r7: ok");