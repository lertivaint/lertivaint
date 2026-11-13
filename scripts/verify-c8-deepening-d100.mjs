#!/usr/bin/env node
/**
 * C8 ölçek D %100 — SDL derinlik (secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/SDL_COMPETITOR_D100.md",
  "crates/lertiva-core/src/sdl_depth.rs",
  "docs/SDL_PRODUCT_B8.md",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c8-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const depth = readFileSync("crates/lertiva-core/src/sdl_depth.rs", "utf8");
for (const needle of [
  "D100_SDL_SURFACES",
  "c8_sdl_depth_competitor_gate",
  "sdl_depth_host_status",
]) {
  if (!depth.includes(needle)) {
    console.error(`verify-c8-deepening-d100: depth missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("sdl_depth_host_status")) {
  console.error("verify-c8-deepening-d100: UI must call sdl_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c8-sdl-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core c8_sdl --quiet", { stdio: "inherit" });

console.log("verify-c8-deepening-d100: ok (ölçek D SDL %100)");
