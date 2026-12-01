#!/usr/bin/env node
/** CPF-2 OSR %100 — R-6 çoklu sekme LVOS. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF2_OSR_GPU_100.md"), "utf8");
if (!plan.includes("verify-cpf2-osr-100-r6.mjs")) {
  errors.push("CPF2_OSR_GPU_100.md: r6 verify");
}
if (!plan.includes("cpf2-osr-multi-tab-lvos-v1")) {
  errors.push("CPF2_OSR_GPU_100.md: multi-tab lvos contract");
}

for (const rel of [
  "scripts/osr-multi-tab-lvos-mock-smoke.mjs",
  "scripts/mac-explorer-osr-multi-tab-lvos-smoke.sh",
  "scripts/bundled-multi-tab-lvos-assert.mjs",
  "testdata/osr/cpf2-osr-multi-tab-lvos-fixture.json",
  "scripts/mac-explorer-bundled-renderer-multi-tab-smoke.sh",
  "scripts/verify-cpf1-cef-motor-100-r4.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const chain = fs.readFileSync(
  path.join(root, "scripts/bundled-smoke-chain-nav-from-out.mjs"),
  "utf8",
);
if (!chain.includes("cpf2OsrMultiTabLvosOk")) {
  errors.push("bundled-smoke-chain-nav: cpf2OsrMultiTabLvosOk");
}

const libRs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!libRs.includes("purge_closed_tab_renderer_assets")) {
  errors.push("explorer-desktop: purge_closed_tab_renderer_assets on close_tab");
}

const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
if (!mainJs.includes("cpf2-osr-multi-tab-lvos-v1")) {
  errors.push("main.js: cpf2-osr-multi-tab-lvos-v1 contract");
}
if (!mainJs.includes("discardStaleOsrLayoutForTab")) {
  errors.push("main.js: discardStaleOsrLayoutForTab on shm mismatch");
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf2-osr-multi-tab-lvos-fixture.json"), "utf8"),
);
if (fx.motor_contract !== "cpf1-motor-multi-tab-v1" || fx.tab_ids.length < fx.min_tabs) {
  errors.push("fixture: motor alignment");
}

if (errors.length) {
  console.error("verify-cpf2-osr-100-r6: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/osr-multi-tab-lvos-mock-smoke.mjs", { cwd: root, stdio: "pipe" });
  execSync("node scripts/verify-cpf1-cef-motor-100-r4.mjs", { cwd: root, stdio: "pipe" });
} catch (e) {
  console.error("verify-cpf2-osr-100-r6: FAIL — mock or motor r4");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf2-osr-100-r6: ok");