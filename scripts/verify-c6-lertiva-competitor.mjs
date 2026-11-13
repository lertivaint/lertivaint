#!/usr/bin/env node
import { existsSync } from "node:fs";
import { execSync } from "node:child_process";

if (!existsSync("docs/LERTIVA_COMPETITOR_PARITY.md")) {
  console.error("verify-c6-lertiva-competitor: missing LERTIVA_COMPETITOR_PARITY.md");
  process.exit(1);
}
execSync("node scripts/verify-b6-lertiva-roundtrip.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-integration-http c6_tenant", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell b6_lertiva", { stdio: "inherit" });
console.log("verify-c6-lertiva-competitor: ok");
