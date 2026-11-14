#!/usr/bin/env node
/**
 * Chrome P23 S126 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P23.md", "utf8");
if (!doc.includes("**S126**") || !doc.includes("SHELL_CHROME_P23_MERGE")) {
  console.error("verify-shell-chrome-p23-s126: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p23_merge_stub")) {
  console.error("verify-shell-chrome-p23-s126: p23_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p23-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p23-s126: ok");
