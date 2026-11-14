#!/usr/bin/env node
/**
 * Chrome P25 S131 — bookmark-bar inert keyboard tour.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P25.md", "utf8");
if (!doc.includes("**S131**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p25-s131: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_bookmark_bar_tour_stub")) {
  console.error("verify-shell-chrome-p25-s131: inert_bookmark_bar_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P25 S131") || !spec.includes("shell-settings-panel")) {
  console.error("verify-shell-chrome-p25-s131: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s131_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p25-s131: ok");