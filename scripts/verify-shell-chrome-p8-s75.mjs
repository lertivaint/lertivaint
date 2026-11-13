#!/usr/bin/env node
/**
 * Chrome P8 S75 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P8.md", "utf8");
if (!doc.includes("**S75**") || !doc.includes("SHELL_CHROME_P8_MERGE")) {
  console.error("verify-shell-chrome-p8-s75: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p8_merge_stub")) {
  console.error("verify-shell-chrome-p8-s75: p8_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p8-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p8-s75: ok");
