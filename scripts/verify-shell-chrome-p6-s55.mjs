#!/usr/bin/env node
/**
 * Chrome P6 S55 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P6.md", "utf8");
if (!doc.includes("**S55**") || !doc.includes("SHELL_CHROME_P6_MERGE")) {
  console.error("verify-shell-chrome-p6-s55: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p6_merge_stub")) {
  console.error("verify-shell-chrome-p6-s55: p6_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p6-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p6-s55: ok");
