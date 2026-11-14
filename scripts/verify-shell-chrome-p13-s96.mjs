#!/usr/bin/env node
/**
 * Chrome P13 S96 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P13.md", "utf8");
if (!doc.includes("**S96**") || !doc.includes("SHELL_CHROME_P13_MERGE")) {
  console.error("verify-shell-chrome-p13-s96: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p13_merge_stub")) {
  console.error("verify-shell-chrome-p13-s96: p13_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p13-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p13-s96: ok");
