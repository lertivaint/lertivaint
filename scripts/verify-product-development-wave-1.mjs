#!/usr/bin/env node
/**
 * Ürün UD2.1 + UD3.1 + UD1.2 (wave 1).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const plan = "docs/PRODUCT_DEVELOPMENT_WAVE.md";
const desktopLib = "apps/explorer-desktop/src-tauri/src/lib.rs";

for (const p of [plan, desktopLib, "apps/explorer-desktop/ui/index.html"]) {
  if (!existsSync(p)) {
    console.error(`verify-product-development-wave-1: missing ${p}`);
    process.exit(1);
  }
}

const lib = readFileSync(desktopLib, "utf8");
for (const cmd of ["shell_go_back", "shell_go_forward", "can_go_back", "can_go_forward"]) {
  if (!lib.includes(cmd)) {
    console.error(`verify-product-development-wave-1: lib.rs missing ${cmd}`);
    process.exit(1);
  }
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!html.includes('id="nav-back"') || !html.includes('id="nav-forward"')) {
  console.error("verify-product-development-wave-1: nav buttons missing in index.html");
  process.exit(1);
}

const shim = readFileSync("crates/lertiva-cef-shim/src/lib.rs", "utf8");
if (!shim.includes("default_shim_library_filename")) {
  console.error("verify-product-development-wave-1: macOS dylib default");
  process.exit(1);
}

const host = readFileSync("crates/lertiva-bridge/src/host.rs", "utf8");
if (!host.includes("resolve_renderer_bin")) {
  console.error("verify-product-development-wave-1: bundle renderer resolve");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell c2_shell_competitor_gate", { stdio: "inherit" });
execSync("cargo test -p lertiva-bridge ud1_renderer", { stdio: "inherit" });

console.log("verify-product-development-wave-1: ok (UD2.1 + UD3.1 + UD1.2)");
