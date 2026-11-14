#!/usr/bin/env node
/** Chrome P28 S139 — nav-form chrome inert; panel toggles exempt. */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P28.md", "utf8");
if (!doc.includes("**S139**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p28-s139: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_nav_form_stub")) {
  console.error("verify-shell-chrome-p28-s139: inert_nav_form_stub forbidden");
  process.exit(1);
}
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("#nav-form-chrome") || !chrome.includes("#nav-form-actions")) {
  console.error("verify-shell-chrome-p28-s139: inert targets incomplete");
  process.exit(1);
}
const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P28 S139") || !spec.includes("history-panel-toggle")) {
  console.error("verify-shell-chrome-p28-s139: tour spec incomplete");
  process.exit(1);
}
execSync("cargo test -p lertiva-shell s139_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p28-s139: ok");