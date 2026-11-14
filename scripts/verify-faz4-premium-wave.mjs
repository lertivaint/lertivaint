#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const rs = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!rs.includes("fn feature_panels_status")) {
  console.error("verify-faz4-premium-wave: feature_panels_status missing");
  process.exit(1);
}

const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
if (!html.includes("feature-panels-hub")) {
  console.error("verify-faz4-premium-wave: feature panels hub missing");
  process.exit(1);
}

if (!existsSync("deploy/lertivault-xyz/index.html")) {
  console.error("verify-faz4-premium-wave: vitrin missing");
  process.exit(1);
}

for (const script of [
  "verify-c10-extensions-competitor.mjs",
  "verify-c11-devtools-competitor.mjs",
  "verify-c12-mobile-competitor.mjs",
  "verify-c13-sync-competitor.mjs",
]) {
  execSync(`node scripts/${script}`, { stdio: "inherit" });
}
console.log("verify-faz4-premium-wave: ok");