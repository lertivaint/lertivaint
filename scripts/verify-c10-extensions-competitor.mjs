#!/usr/bin/env node
import { existsSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/EXTENSIONS_COMPETITOR_PARITY.md")) {
  console.error("verify-c10-extensions-competitor: missing doc");
  process.exit(1);
}
execSync("node scripts/verify-b10-extensions-mvp.mjs", { stdio: "inherit" });
execSync("node scripts/verify-product-finish-pf11-extensions.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-extensions c10_", { stdio: "inherit" });
console.log("verify-c10-extensions-competitor: ok");
