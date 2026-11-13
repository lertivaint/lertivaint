#!/usr/bin/env node
/**
 * Chrome P24 S128 — find-bar inert keyboard tour.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P24.md", "utf8");
if (!doc.includes("**S128**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p24-s128: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_find_bar_tour_stub")) {
  console.error("verify-shell-chrome-p24-s128: inert_find_bar_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P24 S128") || !spec.includes("shell-settings-panel")) {
  console.error("verify-shell-chrome-p24-s128: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s128_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p24-s128: ok");
