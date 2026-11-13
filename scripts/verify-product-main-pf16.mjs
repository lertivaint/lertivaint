#!/usr/bin/env node
/**
 * PF16 — `main` push: PF01–PF15 (16 faz) + ürün geliştirme wave kapıları.
 */
import { existsSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/PRODUCT_FINISH_100.md")) {
  console.error("verify-product-main-pf16: missing PRODUCT_FINISH_100.md");
  process.exit(1);
}

execSync("node scripts/verify-product-finish-100.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-development-100.mjs", { stdio: "inherit" });
if (existsSync("scripts/verify-product-development-merge-a1.mjs")) {
  execSync("node scripts/verify-product-development-merge-a1.mjs", { stdio: "inherit" });
}

console.log("verify-product-main-pf16: ok (PF16 + UD waves on main)");
