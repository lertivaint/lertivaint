#!/usr/bin/env node
/**
 * Ürün derinleştirme wave 10 — UD7.1 kabuk kalıcılığı (Win/mac yolları).
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const shell = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const ux = readFileSync("docs/SHELL_UX_100.md", "utf8");

if (!shell.includes("APPDATA") || !shell.includes("Application Support")) {
  console.error("verify-product-development-wave-10: cross-platform persist paths");
  process.exit(1);
}
if (!ux.includes("%APPDATA%")) {
  console.error("verify-product-development-wave-10: SHELL_UX_100 windows path");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell b2_persist_path_platform_default --quiet", {
  stdio: "inherit",
});
execSync("node scripts/verify-b2-shell-e2e.mjs", { stdio: "inherit" });

console.log("verify-product-development-wave-10: ok (UD7.1)");
