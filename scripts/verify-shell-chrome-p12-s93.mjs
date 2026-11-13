#!/usr/bin/env node
/**
 * Chrome P12 S93 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P12.md", "utf8");
if (!doc.includes("**S93**") || !doc.includes("SHELL_CHROME_P12_MERGE")) {
  console.error("verify-shell-chrome-p12-s93: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p12_merge_stub")) {
  console.error("verify-shell-chrome-p12-s93: p12_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p12-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p12-s93: ok");
