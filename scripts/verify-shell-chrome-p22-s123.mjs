#!/usr/bin/env node
/**
 * Chrome P22 S123 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P22.md", "utf8");
if (!doc.includes("**S123**") || !doc.includes("SHELL_CHROME_P22_MERGE")) {
  console.error("verify-shell-chrome-p22-s123: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p22_merge_stub")) {
  console.error("verify-shell-chrome-p22-s123: p22_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p22-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p22-s123: ok");
