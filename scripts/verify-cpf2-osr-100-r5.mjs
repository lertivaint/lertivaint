#!/usr/bin/env node
/** CPF-2 OSR %100 — R-5 arm64 compositor zorunlu. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r5.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r5 verify");
}
if (!plan.includes("cpf2-osr-arm64-compositor-v1")) {
  errors.push("CPF2_OSR_GPU_100.md: arm64 compositor contract");
}

for (const rel of [
  "scripts/osr-arm64-compositor-mock-smoke.mjs",
  "scripts/mac-explorer-osr-arm64-compositor-smoke.sh",
  "testdata/osr/cpf2-osr-arm64-compositor-fixture.json",
  "scripts/verify-explorer-osr-compositor-gate.mjs",
  "scripts/mac-explorer-app-gui-osr-smoke.sh",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("maybeCompositorAttachProbe")) {
  errors.push("main.js: maybeCompositorAttachProbe");
}
if (!mainJs.includes("cpf2-osr-arm64-compositor-v1")) {
  errors.push("main.js: cpf2-osr-arm64-compositor-v1 contract");
}
if (!mainJs.includes("maybeArm64CompositorSignoffAfterLvosPaint")) {
  errors.push("main.js: maybeArm64CompositorSignoffAfterLvosPaint");
}

const p100 = fs.readFileSync(path.join(root, "scripts/verify-osr-p100-parity-matrix.mjs"), "utf8");
if (!p100.includes("apple_silicon_compositor")) {
  errors.push("verify-osr-p100-parity-matrix: apple_silicon");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-arm64-compositor-fixture.json"), "utf8"),
);
if (fx.matrix_profile !== "apple_silicon_compositor" || !fx.compositor_capable) {
  errors.push("fixture: arm64 compositor");
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r5: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

for (const cmd of [
  "node scripts/verify-explorer-osr-compositor-gate.mjs",
  "node scripts/osr-arm64-compositor-mock-smoke.mjs",
]) {
  try {
    execSync(cmd, { cwd: root, stdio: "pipe" });
  } catch (e) {
    console.error(`verify-cpf2-osr-100-r5: FAIL — ${cmd}`);
    console.error(String(e.stderr || e.stdout || e));
    process.exit(1);
  }
}

console.log("verify-cpf2-osr-100-r5: ok");