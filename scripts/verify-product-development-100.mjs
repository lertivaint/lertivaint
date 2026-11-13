#!/usr/bin/env node
import { existsSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/PRODUCT_DEVELOPMENT_WAVE.md")) {
  console.error("verify-product-development-100: missing plan");
  process.exit(1);
}

const waves = [
  "verify-product-development-wave-1.mjs",
  "verify-product-development-wave-2.mjs",
  "verify-product-development-wave-3.mjs",
  "verify-product-development-wave-4.mjs",
  "verify-product-development-wave-5.mjs",
  "verify-product-development-wave-6.mjs",
  "verify-product-development-wave-7.mjs",
  "verify-product-development-wave-8.mjs",
  "verify-product-development-wave-9.mjs",
  "verify-product-development-wave-10.mjs",
];
for (const w of waves) {
  const path = `scripts/${w}`;
  if (!existsSync(path)) {
    console.error(`verify-product-development-100: missing ${path}`);
    process.exit(1);
  }
  execSync(`node ${path}`, { stdio: "inherit" });
}

console.log(`verify-product-development-100: ok (${waves.length} wave verifier(s))`);
