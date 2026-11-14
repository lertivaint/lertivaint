#!/usr/bin/env node
/**
 * Chrome P25 S132 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P25.md", "utf8");
if (!doc.includes("**S132**") || !doc.includes("SHELL_CHROME_P25_MERGE")) {
  console.error("verify-shell-chrome-p25-s132: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p25_merge_stub")) {
  console.error("verify-shell-chrome-p25-s132: p25_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p25-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p25-s132: ok");