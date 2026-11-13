#!/usr/bin/env node
/**
 * Chrome P5 S51 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P5.md", "utf8");
if (!doc.includes("**S51**") || !doc.includes("SHELL_CHROME_P5_MERGE")) {
  console.error("verify-shell-chrome-p5-s51: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p5_merge_stub")) {
  console.error("verify-shell-chrome-p5-s51: p5_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p5-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p5-s51: ok");
