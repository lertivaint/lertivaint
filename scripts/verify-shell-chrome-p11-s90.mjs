#!/usr/bin/env node
/**
 * Chrome P11 S90 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P11.md", "utf8");
if (!doc.includes("**S90**") || !doc.includes("SHELL_CHROME_P11_MERGE")) {
  console.error("verify-shell-chrome-p11-s90: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p11_merge_stub")) {
  console.error("verify-shell-chrome-p11-s90: p11_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p11-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p11-s90: ok");
