#!/usr/bin/env node
/**
 * Chrome P16 S105 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P16.md", "utf8");
if (!doc.includes("**S105**") || !doc.includes("SHELL_CHROME_P16_MERGE")) {
  console.error("verify-shell-chrome-p16-s105: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p16_merge_stub")) {
  console.error("verify-shell-chrome-p16-s105: p16_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p16-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p16-s105: ok");
