#!/usr/bin/env node
/**
 * Chrome P4 S42 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P4.md", "utf8");
if (!doc.includes("**S42**") || !doc.includes("SHELL_CHROME_P4_MERGE")) {
  console.error("verify-shell-chrome-p4-s42: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p4_merge_stub")) {
  console.error("verify-shell-chrome-p4-s42: p4_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p4-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p4-s42: ok");
