#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P30.md", "utf8");
if (!doc.includes("**S145**") || !doc.includes("persist v39")) process.exit(1);
if (readFileSync("crates/lertiva-shell/src/lib.rs", "utf8").includes("inert_hidden_panels_stub")) {
  process.exit(1);
}
if (!readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8").includes("P30 S145")) process.exit(1);
execSync("cargo test -p lertiva-shell s145_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p30-s145: ok");