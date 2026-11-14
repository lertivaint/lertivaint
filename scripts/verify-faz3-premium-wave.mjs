#!/usr/bin/env node
/**
 * Faz 3 premium wave — CEF competitor gate + engine IPC + vitrin engine section.
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "apps/explorer-desktop/src-tauri/src/lib.rs",
  "deploy/lertivault-xyz/index.html",
  "scripts/stage-macos-cef-for-bundle.sh",
]) {
  if (!existsSync(p)) {
    console.error(`verify-faz3-premium-wave: missing ${p}`);
    process.exit(1);
  }
}

const rs = readFileSync("apps/explorer-desktop/src-tauri/src/lib.rs", "utf8");
if (!rs.includes("fn shell_engine_status")) {
  console.error("verify-faz3-premium-wave: shell_engine_status missing");
  process.exit(1);
}

const vitrin = readFileSync("deploy/lertivault-xyz/index.html", "utf8");
if (!vitrin.includes('id="engine"')) {
  console.error("verify-faz3-premium-wave: vitrin engine section missing");
  process.exit(1);
}

execSync("node scripts/verify-c3-cef-competitor.mjs", { stdio: "inherit" });
console.log("verify-faz3-premium-wave: ok");