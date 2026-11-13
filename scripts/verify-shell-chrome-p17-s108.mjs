#!/usr/bin/env node
/**
 * Chrome P17 S108 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P17.md", "utf8");
if (!doc.includes("**S108**") || !doc.includes("SHELL_CHROME_P17_MERGE")) {
  console.error("verify-shell-chrome-p17-s108: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p17_merge_stub")) {
  console.error("verify-shell-chrome-p17-s108: p17_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p17-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p17-s108: ok");
