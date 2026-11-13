#!/usr/bin/env node
/**
 * Chrome P19 S114 — merge kapısı giriş noktası.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P19.md", "utf8");
if (!doc.includes("**S114**") || !doc.includes("SHELL_CHROME_P19_MERGE")) {
  console.error("verify-shell-chrome-p19-s114: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("p19_merge_stub")) {
  console.error("verify-shell-chrome-p19-s114: p19_merge_stub forbidden");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p19-merge.mjs", { stdio: "inherit" });
console.log("verify-shell-chrome-p19-s114: ok");
