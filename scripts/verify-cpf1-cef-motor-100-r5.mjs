#!/usr/bin/env node
/** CPF-1 motor %100 — R-5 Big Sur günlük stabilite (Helper, ICU, cef_load_library). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const plan = fs.readFileSync(path.join(root, "docs/CPF1_CEF_MOTOR_100.md"), "utf8");
if (!plan.includes("verify-cpf1-cef-motor-100-r5.mjs")) {
  errors.push("CPF1_CEF_MOTOR_100.md: r5 verify missing");
}
if (!plan.includes("mac-explorer-cef-big-sur-stability-smoke.sh")) {
  errors.push("CPF1_CEF_MOTOR_100.md: big-sur stability smoke");
}

const fixturePath = path.join(root, "testdata/cef/cpf1-motor-big-sur-stability-fixture.json");
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== "cpf1-motor-big-sur-stability-v1") {
  errors.push("cpf1-motor-big-sur-stability-fixture.json: contract");
}

for (const rel of [
  "scripts/mac-explorer-cef-icu-status.sh",
  "scripts/mac-explorer-preflight-big-sur-skip.sh",
  "scripts/mac-explorer-cef-big-sur-stability-smoke.sh",
  "scripts/stage-macos-cef-helper-app.sh",
  "scripts/playwright-smoke-available.sh",
]) {
  if (!fs.existsSync(path.join(root, rel))) {
    errors.push(`missing ${rel}`);
  }
}

const bundled = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-bundled-renderer-smoke.sh"),
  "utf8",
);
if (!bundled.includes("cef_load_library") || !bundled.includes("DYLD_FRAMEWORK_PATH")) {
  errors.push("bundled-renderer-smoke: cef_load_library / DYLD_FRAMEWORK_PATH policy note");
}
if (/export DYLD_FRAMEWORK_PATH/.test(bundled)) {
  errors.push("bundled-renderer-smoke: must not export DYLD_FRAMEWORK_PATH");
}

const vitrin = fs.readFileSync(path.join(root, "scripts/mac-vitrin-publish-cef-auto.sh"), "utf8");
if (!vitrin.includes("unset") || !vitrin.includes("DYLD_FRAMEWORK_PATH")) {
  errors.push("mac-vitrin-publish-cef-auto: unset DYLD_FRAMEWORK_PATH");
}

const macLoad = fs.readFileSync(
  path.join(root, "native/cef_osr_shim/lertiva_cef_osr_mac_load.mm"),
  "utf8",
);
if (!macLoad.includes("cef_load_library")) {
  errors.push("lertiva_cef_osr_mac_load.mm: cef_load_library");
}

const helperStage = fs.readFileSync(
  path.join(root, "scripts/stage-macos-cef-helper-app.sh"),
  "utf8",
);
if (!helperStage.includes("icudtl.dat")) {
  errors.push("stage-macos-cef-helper-app: icudtl.dat");
}

const bigSurSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-cef-big-sur-stability-smoke.sh"),
  "utf8",
);
if (!bigSurSh.includes("cpf1-motor-big-sur-stability-v1")) {
  errors.push("big-sur stability smoke: contract stamp");
}

const bridgeRs = fs.readFileSync(path.join(root, "crates/lertiva-bridge/src/renderer_env.rs"), "utf8");
if (!bridgeRs.includes("cpf1_motor_r5_bundled_child_no_dyld_framework_inject")) {
  errors.push("lertiva-bridge: cpf1_motor_r5_bundled_child_no_dyld_framework_inject test");
}

const ops = fs.readFileSync(path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"), "utf8");
if (!ops.includes("mac-explorer-cef-big-sur-stability-smoke.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: R-5 stability smoke");
}

if (errors.length) {
  console.error("verify-cpf1-cef-motor-100-r5: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

if (process.platform === "darwin") {
  try {
    execSync(
      "cargo test -p lertiva-bridge cpf1_motor_r5_bundled_child_no_dyld_framework_inject --quiet",
      { cwd: root, stdio: "pipe" },
    );
  } catch (e) {
    console.error("verify-cpf1-cef-motor-100-r5: FAIL — cargo test");
    console.error(String(e.stderr || e.stdout || e));
    process.exit(1);
  }
}

console.log("verify-cpf1-cef-motor-100-r5: ok");