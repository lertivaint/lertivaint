#!/usr/bin/env node
/** Chrome P27 S138 — merge gate slice. */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P27.md", "utf8");
if (!doc.includes("**S138**")) {
  console.error("verify-shell-chrome-p27-s138: doc incomplete");
  process.exit(1);
}

execSync("node scripts/verify-shell-chrome-p27-merge.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s138_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p27-s138: ok");