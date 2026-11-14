#!/usr/bin/env node
/**
 * Chrome P18 S111 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P18.md", "utf8");
if (!doc.includes("**S111**") || !doc.includes("SHELL_CHROME_P18_MERGE")) {
  console.error("verify-shell-chrome-p18-s111: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p18_merge_stub")) {
  console.error("verify-shell-chrome-p18-s111: p18_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p18-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p18-s111: ok");
