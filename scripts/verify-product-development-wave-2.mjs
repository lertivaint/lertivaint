#!/usr/bin/env node
/**
 * Ürün UD2.2 + UD1.1 + UD1.3 (wave 2).
 */
import { readFileSync, existsSync } from "node:fs";
import { execSync } from "node:child_process";

const rendererToml = readFileSync("crates/lertiva-renderer/Cargo.toml", "utf8");
const explorerToml = readFileSync("apps/explorer-renderer/Cargo.toml", "utf8");
const libDesktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
const modRs = readFileSync("crates/lertiva-renderer/src/engine/mod.rs", "utf8");
const rendererEnv = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");

if (!rendererToml.includes('default = ["cef-embed"]')) {
  console.error("verify-product-development-wave-2: lertiva-renderer default cef-embed");
  process.exit(1);
}
if (!explorerToml.includes('default = ["cef-embed"]')) {
  console.error("verify-product-development-wave-2: explorer-renderer default cef-embed");
  process.exit(1);
}
if (!libDesktop.includes("active_location")) {
  console.error("verify-product-development-wave-2: ShellChromeView.active_location");
  process.exit(1);
}
if (!mainJs.includes("shell.active_location")) {
  console.error("verify-product-development-wave-2: omnibox snapshot sync");
  process.exit(1);
}
if (!modRs.includes("default_paint_backend")) {
  console.error("verify-product-development-wave-2: default_paint_backend");
  process.exit(1);
}
if (!rendererEnv.includes('"cef-embed".into()')) {
  console.error("verify-product-development-wave-2: production paint default cef-embed");
  process.exit(1);
}
if (!readFileSync("crates/lertiva-renderer/src/engine/mock.rs", "utf8").includes("cef-embed-error:shim-missing")) {
  console.error("verify-product-development-wave-2: UD1.3 error label");
  process.exit(1);
}
if (!readFileSync("crates/lertiva-renderer/src/engine/osr.rs", "utf8").includes("error_osr_placeholder")) {
  console.error("verify-product-development-wave-2: error_osr_placeholder");
  process.exit(1);
}

execSync("cargo test -p lertiva-renderer ud13_cef_embed_error", { stdio: "inherit" });

console.log("verify-product-development-wave-2: ok (UD2.2 + UD1.1 + UD1.3)");
