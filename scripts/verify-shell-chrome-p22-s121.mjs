#!/usr/bin/env node
/**
 * Chrome P22 S121 — nav-error/render-status inert.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P22.md", "utf8");
if (!doc.includes("**S121**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p22-s121: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_status_stub")) {
  console.error("verify-shell-chrome-p22-s121: inert_status_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("#nav-error") || !chrome.includes("#render-status")) {
  console.error("verify-shell-chrome-p22-s121: inert targets missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P22 S121") || !spec.includes("#nav-error")) {
  console.error("verify-shell-chrome-p22-s121: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s121_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p22-s121: ok");
