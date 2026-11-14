#!/usr/bin/env node
/**
 * Chrome P7 S69 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P7.md", "utf8");
if (!doc.includes("**S69**") || !doc.includes("SHELL_CHROME_P7_MERGE")) {
  console.error("verify-shell-chrome-p7-s69: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p7_merge_stub")) {
  console.error("verify-shell-chrome-p7-s69: p7_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p7-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p7-s69: ok");
