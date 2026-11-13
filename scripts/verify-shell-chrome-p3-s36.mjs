#!/usr/bin/env node
/**
 * Chrome P3 S36 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P3.md", "utf8");
if (!doc.includes("**S36**") || !doc.includes("SHELL_CHROME_P3_MERGE")) {
  console.error("verify-shell-chrome-p3-s36: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p3_merge_stub")) {
  console.error("verify-shell-chrome-p3-s36: p3_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p3-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p3-s36: ok");
