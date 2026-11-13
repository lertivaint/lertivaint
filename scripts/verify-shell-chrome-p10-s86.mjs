#!/usr/bin/env node
/**
 * Chrome P10 S86 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P10.md", "utf8");
if (!doc.includes("**S86**") || !doc.includes("SHELL_CHROME_P10_MERGE")) {
  console.error("verify-shell-chrome-p10-s86: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p10_merge_stub")) {
  console.error("verify-shell-chrome-p10-s86: p10_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p10-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p10-s86: ok");
