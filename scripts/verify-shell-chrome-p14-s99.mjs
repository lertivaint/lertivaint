#!/usr/bin/env node
/**
 * Chrome P14 S99 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P14.md", "utf8");
if (!doc.includes("**S99**") || !doc.includes("SHELL_CHROME_P14_MERGE")) {
  console.error("verify-shell-chrome-p14-s99: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p14_merge_stub")) {
  console.error("verify-shell-chrome-p14-s99: p14_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p14-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p14-s99: ok");
