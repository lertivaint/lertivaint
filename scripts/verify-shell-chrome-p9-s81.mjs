#!/usr/bin/env node
/**
 * Chrome P9 S81 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P9.md", "utf8");
if (!doc.includes("**S81**") || !doc.includes("SHELL_CHROME_P9_MERGE")) {
  console.error("verify-shell-chrome-p9-s81: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p9_merge_stub")) {
  console.error("verify-shell-chrome-p9-s81: p9_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p9-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p9-s81: ok");
