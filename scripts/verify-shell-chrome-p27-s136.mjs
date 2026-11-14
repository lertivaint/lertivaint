#!/usr/bin/env node
/** Chrome P27 S136 — tab strip + omnibox inert when side panel open. */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P27.md", "utf8");
if (!doc.includes("**S136**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p27-s136: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_omnibox_stub")) {
  console.error("verify-shell-chrome-p27-s136: inert_omnibox_stub forbidden");
  process.exit(1);
}
const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes(".tab-strip") || !chrome.includes('"#omnibox"')) {
  console.error("verify-shell-chrome-p27-s136: inert targets incomplete");
  process.exit(1);
}
const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P27 S136") || !spec.includes("#omnibox")) {
  console.error("verify-shell-chrome-p27-s136: tour spec incomplete");
  process.exit(1);
}
execSync("cargo test -p lertiva-shell s136_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p27-s136: ok");