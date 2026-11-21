#!/usr/bin/env node
/** Kabuk içi CPF-3 akıcılık diagnostik yüzeyi. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const html = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8",
);
const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const chrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
const cargo = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/Cargo.toml"),
  "utf8",
);

if (!html.includes('data-shell-fluidity-diag-contract="shell-fluidity-diag-v1"')) {
  errors.push("index.html: diag contract");
}
if (!html.includes("id=\"shell-fluidity-diag-refresh\"")) {
  errors.push("index.html: refresh button");
}
if (!lib.includes('SHELL_FLUIDITY_DIAG_SURFACE_CONTRACT: &str = "shell-fluidity-diag-v1"')) {
  errors.push("lib.rs: diag contract");
}
if (!lib.includes("fn shell_open_web_inspector")) {
  errors.push("lib.rs: shell_open_web_inspector");
}
if (!chrome.includes("initShellFluidityDiagSurface")) {
  errors.push("shell-chrome.js: initShellFluidityDiagSurface");
}
if (!cargo.includes('features = ["devtools"]')) {
  errors.push("Cargo.toml: tauri devtools feature");
}

if (errors.length) {
  console.error("verify-shell-fluidity-diag-surface: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-shell-fluidity-diag-surface: ok");