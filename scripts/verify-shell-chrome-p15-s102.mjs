#!/usr/bin/env node
/**
 * Chrome P15 S102 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P15.md", "utf8");
if (!doc.includes("**S102**") || !doc.includes("SHELL_CHROME_P15_MERGE")) {
  console.error("verify-shell-chrome-p15-s102: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p15_merge_stub")) {
  console.error("verify-shell-chrome-p15-s102: p15_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p15-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p15-s102: ok");
