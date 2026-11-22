#!/usr/bin/env node
/**
 * B3 — CEF üretim smoke (E3 + pin matris + fixture URL'ler).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/CEF_BINARY_MATRIX.md",
  "docs/CEF_PRODUCTION.md",
  "testdata/cef/production-smoke-urls.json",
  "scripts/run-cef-production-smoke.sh",
]) {
  if (!existsSync(p)) {
    console.error(`verify-b3-cef-production-smoke: missing ${p}`);
    process.exit(1);
  }
}

const matrix = readFileSync("docs/CEF_BINARY_MATRIX.md", "utf8");
if (!matrix.includes("LERTIVAINT_CEF_PIN")) {
  console.error("verify-b3-cef-production-smoke: CEF_BINARY_MATRIX must document CEF pin");
  process.exit(1);
}
if (!matrix.includes("macOS arm64")) {
  console.error(
    "verify-b3-cef-production-smoke: CEF_BINARY_MATRIX must list macOS arm64 (Dβ2)"
  );
  process.exit(1);
}

const fixtures = JSON.parse(
  readFileSync("testdata/cef/production-smoke-urls.json", "utf8")
);
if (!Array.isArray(fixtures.urls) || fixtures.urls.length < 1) {
  console.error("verify-b3-cef-production-smoke: need fixture urls");
  process.exit(1);
}

const ui = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!ui.includes("cef-embed-error:") || !ui.includes("nav-error-texture")) {
  console.error(
    "verify-b3-cef-production-smoke: main.js must surface CEF texture errors"
  );
  process.exit(1);
}

const renderer = readFileSync("crates/lertiva-renderer/src/lib.rs", "utf8");
if (!renderer.includes("paint_tick_with_global")) {
  console.error("verify-b3-cef-production-smoke: renderer must use paint_tick_with_global");
  process.exit(1);
}
const shimH = readFileSync("native/cef_osr_shim/lertiva_cef_osr.h", "utf8");
if (!shimH.includes("lertiva_cef_osr_repaint_cached")) {
  console.error("verify-b3-cef-production-smoke: missing repaint_cached ABI");
  process.exit(1);
}

const r1 = readFileSync("crates/lertiva-shell/src/cpf5r1_macos_sandbox.rs", "utf8");
if (!r1.includes("cef_subprocess_helper_ready")) {
  console.error(
    "verify-b3-cef-production-smoke: cpf5r1 must expose cef_subprocess_helper_ready"
  );
  process.exit(1);
}

const sf5 = readFileSync(
  "crates/lertiva-shell/src/cpf5_sandbox_sf5_cef_helper_release.rs",
  "utf8",
);
if (!sf5.includes("cef_subprocess_helper_release_blocker_active")) {
  console.error("verify-b3-cef-production-smoke: SF-5 release blocker API missing");
  process.exit(1);
}

execSync("node scripts/verify-e3-engine.mjs", { stdio: "inherit" });
execSync("node scripts/verify-cpf5-sandbox-sf5-cef-helper-release.mjs", {
  stdio: "inherit",
});
execSync("bash scripts/run-cef-production-smoke.sh", { stdio: "inherit" });

console.log("verify-b3-cef-production-smoke: ok");
