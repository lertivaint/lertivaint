#!/usr/bin/env node
/** CPF-2 OSR %100 — R-2 resize / last-frame ghost. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r2.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r2 verify");
}
if (!plan.includes("cpf2-osr-resize-ghost-v1")) {
  errors.push("CPF2_OSR_GPU_100.md: resize ghost contract");
}

for (const rel of [
  "scripts/mac-explorer-osr-resize-ghost-smoke.sh",
  "scripts/osr-resize-ghost-mock-smoke.mjs",
  "testdata/osr/cpf2-osr-resize-ghost-fixture.json",
  "scripts/bundled-osr-blank-frame-assert.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
if (!mainJs.includes("keepOsrFrame")) {
  errors.push("main.js: keepOsrFrame policy");
}
if (!mainJs.includes("compositorVisibleFallbackIfNeeded")) {
  errors.push("main.js: compositorVisibleFallbackIfNeeded");
}
if (!mainJs.includes("cpf2-osr-resize-ghost-v1")) {
  errors.push("main.js: cpf2-osr-resize-ghost-v1 resize ghost hold");
}
if (!mainJs.includes("markOsrResizeGhostHold")) {
  errors.push("main.js: markOsrResizeGhostHold");
}

const p100 = fs.readFileSync(path.join(root, "docs/EXPLORER_OSR_COMPETITOR_PARITY.md"), "utf8");
if (!p100.includes("wave8-last-frame")) {
  errors.push("EXPLORER_OSR_COMPETITOR_PARITY: wave8");
}

const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-resize-ghost-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-resize-ghost-v1") {
  errors.push("fixture: contract");
}

const ghostSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-resize-ghost-smoke.sh"),
  "utf8",
);
if (!ghostSh.includes("cpf2-osr-resize-ghost-v1")) {
  errors.push("resize-ghost smoke: contract stamp");
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r2: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/osr-resize-ghost-mock-smoke.mjs", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf2-osr-100-r2: FAIL — mock smoke");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf2-osr-100-r2: ok");