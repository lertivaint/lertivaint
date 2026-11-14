#!/usr/bin/env node
/**
 * Chrome P20 S117 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P20.md", "utf8");
if (!doc.includes("**S117**") || !doc.includes("SHELL_CHROME_P20_MERGE")) {
  console.error("verify-shell-chrome-p20-s117: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p20_merge_stub")) {
  console.error("verify-shell-chrome-p20-s117: p20_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p20-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p20-s117: ok");
