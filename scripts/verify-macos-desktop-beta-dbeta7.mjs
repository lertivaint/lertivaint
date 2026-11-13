#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";

const path = "docs/MACOS_BETA_SOAK.md";
if (!existsSync(path)) {
  console.error("verify-macos-desktop-beta-dbeta7: missing MACOS_BETA_SOAK.md");
  process.exit(1);
}

const soak = readFileSync(path, "utf8");
for (const needle of ["P0", "P1", "14 gün", "Known issues"]) {
  if (!soak.includes(needle)) {
    console.error(`verify-macos-desktop-beta-dbeta7: soak doc missing ${needle}`);
    process.exit(1);
  }
}

console.log("verify-macos-desktop-beta-dbeta7: ok");
