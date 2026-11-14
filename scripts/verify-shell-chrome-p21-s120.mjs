#!/usr/bin/env node
/**
 * Chrome P21 S120 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P21.md", "utf8");
if (!doc.includes("**S120**") || !doc.includes("SHELL_CHROME_P21_MERGE")) {
  console.error("verify-shell-chrome-p21-s120: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p21_merge_stub")) {
  console.error("verify-shell-chrome-p21-s120: p21_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p21-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p21-s120: ok");
