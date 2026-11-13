#!/usr/bin/env node
/**
 * Chrome P24 S129 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P24.md", "utf8");
if (!doc.includes("**S129**") || !doc.includes("SHELL_CHROME_P24_MERGE")) {
  console.error("verify-shell-chrome-p24-s129: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p24_merge_stub")) {
  console.error("verify-shell-chrome-p24-s129: p24_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p24-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p24-s129: ok");
