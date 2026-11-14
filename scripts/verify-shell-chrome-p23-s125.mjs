#!/usr/bin/env node
/**
 * Chrome P23 S125 — side panel open flag keyboard tour.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P23.md", "utf8");
if (!doc.includes("**S125**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p23-s125: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("side_panel_open_tour_stub")) {
  console.error("verify-shell-chrome-p23-s125: side_panel_open_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (
  !spec.includes("P23 S125") ||
  !spec.includes("site-permissions-panel") ||
  !spec.includes("shell-settings-panel")
) {
  console.error("verify-shell-chrome-p23-s125: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s125_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p23-s125: ok");
