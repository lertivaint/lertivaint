#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";

execSync("node scripts/verify-program-e1-e13.mjs", { stdio: "inherit" });
for (let i = 1; i <= 13; i += 1) {
  const glob = `scripts/verify-b${i}-`;
  const hit = [
    "verify-b1-core-product.mjs",
    "verify-b2-shell-e2e.mjs",
    "verify-b3-cef-production-smoke.mjs",
    "verify-b4-sandbox-linux-parity.mjs",
    "verify-b5-osr-product.mjs",
    "verify-b6-lertiva-roundtrip.mjs",
    "verify-b7-distribution-product.mjs",
    "verify-b8-sdl-product.mjs",
    "verify-b9-web-compat-product.mjs",
    "verify-b10-extensions-mvp.mjs",
    "verify-b11-devtools-smoke.mjs",
    "verify-b12-mobile-ship-gate.mjs",
    "verify-b13-sync-mvp.mjs",
  ][i - 1];
  if (!existsSync(`scripts/${hit}`)) {
    console.error(`verify-product-finish-pf01-core: missing ${hit}`);
    process.exit(1);
  }
  execSync(`node scripts/${hit}`, { stdio: "inherit" });
}
console.log("verify-product-finish-pf01-core: ok");
