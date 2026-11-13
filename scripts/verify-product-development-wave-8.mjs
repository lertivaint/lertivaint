#!/usr/bin/env node
/**
 * Ürün UD5.2 (wave 8).
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const devtools = readFileSync("crates/lertiva-core/src/devtools.rs", "utf8");
const host = readFileSync("crates/lertiva-bridge/src/host.rs", "utf8");
const desktop = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
const rendererEnv = readFileSync("crates/lertiva-bridge/src/renderer_env.rs", "utf8");

if (
  !devtools.includes("devtools_renderer_restart_needed") ||
  !devtools.includes("ud52_enable_toggle_requires_renderer_restart")
) {
  console.error("verify-product-development-wave-8: devtools UD5.2");
  process.exit(1);
}
if (!host.includes("restart_all_renderers") || !host.includes("ud52_restart_all_clears_children")) {
  console.error("verify-product-development-wave-8: bridge restart");
  process.exit(1);
}
if (
  !desktop.includes("DevToolsApplyView") ||
  !desktop.includes("renderer_restarted") ||
  !desktop.includes("restart_all_renderers")
) {
  console.error("verify-product-development-wave-8: tauri apply + restart");
  process.exit(1);
}
if (!mainJs.includes("devtools-renderer-restarted") || !mainJs.includes("renderer_restarted")) {
  console.error("verify-product-development-wave-8: UI restart hint");
  process.exit(1);
}
if (!rendererEnv.includes("apply_remote_debugging_env")) {
  console.error("verify-product-development-wave-8: renderer env passthrough");
  process.exit(1);
}

execSync("cargo test -p lertiva-core ud52_enable_toggle_requires_renderer_restart", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-bridge ud52_restart_all_clears_children", {
  stdio: "inherit",
});

console.log("verify-product-development-wave-8: ok (UD5.2)");
