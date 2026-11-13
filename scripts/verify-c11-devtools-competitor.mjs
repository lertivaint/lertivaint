#!/usr/bin/env node
import { existsSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/DEVTOOLS_COMPETITOR_PARITY.md")) {
  console.error("verify-c11-devtools-competitor: missing doc");
  process.exit(1);
}
execSync("node scripts/verify-b11-devtools-smoke.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf11b-devtools.mjs", { stdio: "inherit" });
console.log("verify-c11-devtools-competitor: ok");
