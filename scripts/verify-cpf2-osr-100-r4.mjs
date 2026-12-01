#!/usr/bin/env node
/** CPF-2 OSR %100 — R-4 Intel LVOS = görünen piksel. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r4.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r4 verify");
}
if (!plan.includes("cpf2-osr-intel-lvos-v1")) {
  errors.push("CPF2_OSR_GPU_100.md: intel lvos contract");
}

for (const rel of [
  "scripts/osr-intel-lvos-signoff-mock-smoke.mjs",
  "scripts/mac-explorer-osr-intel-lvos-signoff-smoke.sh",
  "testdata/osr/cpf2-osr-intel-lvos-signoff-fixture.json",
  "scripts/mac-explorer-osr-parity-matrix.sh",
  "scripts/bundled-lvos-chain-assert.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("chain-1:1")) {
  errors.push("main.js: chain-1:1 HUD");
}
if (!mainJs.includes("cpf2-osr-intel-lvos-v1")) {
  errors.push("main.js: cpf2-osr-intel-lvos-v1 contract");
}
if (!mainJs.includes("paintShmFrameOntoCanvas") || !mainJs.match(/paintShmFrameOntoCanvas[\s\S]{0,1200}maybeResolutionChainProbe/)) {
  errors.push("main.js: LVOS blit triggers resolution chain probe");
}

const p100 = fs.readFileSync(path.join(root, "docs/EXPLORER_OSR_COMPETITOR_PARITY.md"), "utf8");
if (!p100.includes("x86_64 (Big Sur Intel)")) {
  errors.push("EXPLORER_OSR_COMPETITOR_PARITY: Intel matrix");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-intel-lvos-signoff-fixture.json"), "utf8"),
);
if (fx.matrix_profile !== "intel_big_sur_embedded") {
  errors.push("fixture: matrix_profile");
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r4: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/osr-intel-lvos-signoff-mock-smoke.mjs", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf2-osr-100-r4: FAIL — mock smoke");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf2-osr-100-r4: ok");