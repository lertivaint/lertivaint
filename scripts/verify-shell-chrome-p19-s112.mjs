#!/usr/bin/env node
/**
 * Chrome P19 S112 — yan panel arka plan inert.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P19.md", "utf8");
if (!doc.includes("**S112**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p19-s112: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_inert_stub")) {
  console.error("verify-shell-chrome-p19-s112: side_panel_inert_stub forbidden");
  process.exit(1);
}

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes("syncChromeSidePanelInert") || !chrome.includes("main.viewport")) {
  console.error("verify-shell-chrome-p19-s112: inert sync missing");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P19 S112") || !spec.includes("main.viewport")) {
  console.error("verify-shell-chrome-p19-s112: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s112_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p19-s112: ok");
