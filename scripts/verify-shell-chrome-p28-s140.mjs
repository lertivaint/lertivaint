#!/usr/bin/env node
/** Chrome P28 S140 — nav-form inert keyboard tour. */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P28.md", "utf8");
if (!doc.includes("**S140**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p28-s140: doc incomplete");
  process.exit(1);
}
const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_nav_form_tour_stub")) {
  console.error("verify-shell-chrome-p28-s140: inert_nav_form_tour_stub forbidden");
  process.exit(1);
}
const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P28 S140") || !spec.includes("shell-settings-panel")) {
  console.error("verify-shell-chrome-p28-s140: tour spec incomplete");
  process.exit(1);
}
execSync("cargo test -p lertiva-shell s140_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p28-s140: ok");