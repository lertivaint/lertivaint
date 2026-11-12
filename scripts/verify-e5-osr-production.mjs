#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync, readFileSync } from "node:fs";
import path from "node:path";

const root = process.cwd();

for (const p of [
  "docs/OSR_PRODUCTION.md",
  "crates/lertiva-core/src/osr_production.rs",
]) {
  if (!existsSync(path.join(root, p))) {
    console.error(`verify-e5-osr-production: missing ${p}`);
    process.exit(1);
  }
}

const doc = readFileSync(path.join(root, "docs/OSR_PRODUCTION.md"), "utf8");
for (const needle of [
  "cef_scm_dmabuf_validate",
  "e2e_wired",
  "CPU fallback",
  "blitBgraToCanvas",
]) {
  if (!doc.includes(needle)) {
    console.error(`verify-e5-osr-production: OSR_PRODUCTION.md missing ${needle}`);
    process.exit(1);
  }
}

const desktop = readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8"
);
if (!desktop.includes("osr_production_gate")) {
  console.error("verify-e5-osr-production: missing osr_production_gate command");
  process.exit(1);
}

execSync("cargo test -p lertiva-core osr_production -q", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-core cef_scm_dmabuf_validate_metadata -q", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-core cef_scm_wgpu_e2e_wired -q", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-core metrics_record_sigv4 -q", {
  stdio: "inherit",
  cwd: root,
});

console.log("verify-e5-osr-production: ok");
