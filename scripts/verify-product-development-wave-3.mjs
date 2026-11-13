#!/usr/bin/env node
/**
 * Ürün UD2.3 + UD1.4 (wave 3).
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const coreLib = readFileSync("crates/lertiva-core/src/lib.rs", "utf8");
const rendererLib = readFileSync("crates/lertiva-renderer/src/lib.rs", "utf8");
const shellLib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
const bridgeHost = readFileSync("crates/lertiva-bridge/src/host.rs", "utf8");
const desktopLib = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
const osrRs = readFileSync("crates/lertiva-renderer/src/engine/osr.rs", "utf8");

if (!coreLib.includes("PaintTick")) {
  console.error("verify-product-development-wave-3: IpcPayload::PaintTick");
  process.exit(1);
}
if (!rendererLib.includes("IpcPayload::PaintTick")) {
  console.error("verify-product-development-wave-3: renderer PaintTick handler");
  process.exit(1);
}
if (!shellLib.includes("active_render_meta_cached")) {
  console.error("verify-product-development-wave-3: shell cache API");
  process.exit(1);
}
if (!desktopLib.includes("PreferCachedRender")) {
  console.error("verify-product-development-wave-3: sync_renderer PreferCachedRender");
  process.exit(1);
}
if (!desktopLib.includes("fn osr_paint_tick")) {
  console.error("verify-product-development-wave-3: osr_paint_tick command");
  process.exit(1);
}
if (!bridgeHost.includes("paint_tick_tab")) {
  console.error("verify-product-development-wave-3: bridge paint_tick_tab");
  process.exit(1);
}
if (!mainJs.includes('invoke("osr_paint_tick")')) {
  console.error("verify-product-development-wave-3: UI live loop");
  process.exit(1);
}
if (!osrRs.includes("bump_paint_tick")) {
  console.error("verify-product-development-wave-3: bump_paint_tick");
  process.exit(1);
}

execSync("cargo test -p lertiva-renderer ud14_bump_paint_tick_changes_checksum", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-renderer ud14_paint_tick_recommits_after_navigate", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-shell ud23_tab_keeps_render_meta_on_activate", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-bridge ud14_paint_tick_in_memory_roundtrip", {
  stdio: "inherit",
});

console.log("verify-product-development-wave-3: ok (UD2.3 + UD1.4)");
