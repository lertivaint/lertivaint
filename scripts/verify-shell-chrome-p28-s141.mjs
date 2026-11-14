#!/usr/bin/env node
/** Chrome P28 S141 — merge gate slice. */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P28.md", "utf8");
if (!doc.includes("**S141**")) {
  console.error("verify-shell-chrome-p28-s141: doc incomplete");
  process.exit(1);
}
execSync("node scripts/verify-shell-chrome-p28-merge.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s141_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p28-s141: ok");