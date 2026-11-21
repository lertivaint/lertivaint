#!/usr/bin/env node
/** CPF-1 motor %100 — R-4 çoklu sekme renderer/LVOS kontratı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF1_CEF_MOTOR_100.md"), "utf8");
if (!plan.includes("verify-cpf1-cef-motor-100-r4.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: r4 verify missing");
}

const fixturePath = path.join(root, "testdata/cef/cpf1-motor-multi-tab-fixture.json");
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== "cpf1-motor-multi-tab-v1") {
  errors.push("cpf1-motor-multi-tab-fixture.json: contract");
}

for (const rel of [
  "scripts/mac-explorer-bundled-renderer-multi-tab-smoke.sh",
  "scripts/mac-explorer-bundled-renderer-multi-tab-smoke-mock.mjs",
  "scripts/verify-explorer-p3-tab-ipc.mjs",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const chain = fs.readFileSync(
  path.join(root, "scripts/bundled-smoke-chain-nav-from-out.mjs"),
  "utf8",
);
if (!chain.includes("cpf1MotorMultiTabNavOk")) {
  errors.push("bundled-smoke-chain-nav-from-out.mjs: cpf1MotorMultiTabNavOk");
}

const multiSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-bundled-renderer-multi-tab-smoke.sh"),
  "utf8",
);
if (!multiSh.includes("cpf1-motor-multi-tab-v1")) {
  errors.push("multi-tab smoke: contract stamp");
}
if (!multiSh.includes('LERTIVAINT_OSR_SHM_DIR="${LERTIVAINT_OSR_SHM_DIR:-${PRODUCT_OSR_SHM_DIR}}"')) {
  errors.push("multi-tab smoke: default LERTIVAINT_OSR_SHM_DIR (set -u safe)");
}

const rendererRs = fs.readFileSync(path.join(root, "crates/lertiva-renderer/src/lib.rs"), "utf8");
if (!rendererRs.includes("cpf1_motor_r4_multi_tab_nav_committed")) {
  errors.push("lertiva-renderer: cpf1_motor_r4_multi_tab_nav_committed test");
}

const cefProd = fs.readFileSync(path.join(root, "docs/CEF_PRODUCTION.md"), "utf8");
if (!cefProd.includes("CPF-1R-4") || !cefProd.includes("LERTIVAINT_SHELL_IFRAME_FALLBACK")) {
  errors.push("CEF_PRODUCTION.md: CPF-1R-4 iframe fastpath note");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r4: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

try {
  execSync("node scripts/test-bundled-smoke-chain-nav.mjs", { cwd: root, stdio: "pipe" });
  execSync("cargo test -p lertiva-renderer cpf1_motor_r4_multi_tab_nav_committed --quiet", {
    cwd: root,
    stdio: "pipe",
  });
} catch (e) {
  console.error("verify-cpf1-cef-motor-100-r4: FAIL — tests");
  console.error(String(e.stderr || e.stdout || e));
  process.exit(1);
}

console.log("verify-cpf1-cef-motor-100-r4: ok");