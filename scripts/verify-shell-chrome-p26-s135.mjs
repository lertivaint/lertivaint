#!/usr/bin/env node
/**
 * Chrome P26 S135 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P26.md", "utf8");
if (!doc.includes("**S135**") || !doc.includes("SHELL_CHROME_P26_MERGE")) {
  console.error("verify-shell-chrome-p26-s135: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p26_merge_stub")) {
  console.error("verify-shell-chrome-p26-s135: p26_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p26-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p26-s135: ok");