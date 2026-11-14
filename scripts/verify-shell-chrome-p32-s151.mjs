#!/usr/bin/env node
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P32.md", "utf8");
if (!doc.includes("**S151**") || !doc.includes("persist v39")) process.exit(1);
if (readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8").includes("a11y_theme_stub")) {
  process.exit(1);
}
execSync("cargo test -p lertiva-shell s151_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p32-s151: ok");