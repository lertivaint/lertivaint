#!/usr/bin/env node
/**
 * Ürün tamamlama — tüm PF fazları (kod %100 kapısı).
 */
import { existsSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/PRODUCT_FINISH_100.md")) {
  console.error("verify-product-finish-100: missing PRODUCT_FINISH_100.md");
  process.exit(1);
}

const phases = [
  ["PF01", "scripts/verify-product-finish-pf01-core.mjs"],
  ["PF02", "scripts/verify-macos-desktop-beta-100.mjs"],
  ["PF03", "scripts/verify-product-finish-pf03-cef-platforms.mjs"],
  ["PF04", "scripts/verify-product-finish-pf04-osr-platforms.mjs"],
  ["PF05", "scripts/verify-product-finish-pf05-seccomp-b41.mjs"],
  ["PF06", "scripts/verify-product-finish-pf06-fuzz-matrix.mjs"],
  ["PF07", "scripts/verify-product-finish-pf07-shell.mjs"],
  ["PF08", "scripts/verify-product-finish-pf08-lertiva.mjs"],
  ["PF09", "scripts/verify-product-finish-pf09-distribution.mjs"],
  ["PF10", "scripts/verify-product-finish-pf10-web-compat.mjs"],
  ["PF11", "scripts/verify-product-finish-pf11-extensions.mjs"],
  ["PF11b", "scripts/verify-product-finish-pf11b-devtools.mjs"],
  ["PF12", "scripts/verify-product-finish-pf12-mobile.mjs"],
  ["PF13", "scripts/verify-product-finish-pf13-sync.mjs"],
  ["PF14", "scripts/verify-product-finish-pf14-sdl.mjs"],
  ["PF15", "scripts/verify-product-finish-pf15-deploy.mjs"],
];

let ok = 0;
for (const [label, script] of phases) {
  if (!existsSync(script)) {
    console.error(`verify-product-finish-100: missing ${script} for ${label}`);
    process.exit(1);
  }
  execSync(`node ${script}`, { stdio: "inherit" });
  ok += 1;
}

const pct = Math.round((ok / phases.length) * 100);
console.log(
  `verify-product-finish-100: ok (${ok}/${phases.length} PF — ürün kod %${pct})`
);
