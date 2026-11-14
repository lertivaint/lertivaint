#!/usr/bin/env node
/**
 * Chrome P19 S113 — inert klavye turu.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P19.md", "utf8");
if (!doc.includes("**S113**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p19-s113: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_tour_stub")) {
  console.error("verify-shell-chrome-p19-s113: inert_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (
  !spec.includes("P19 S113") ||
  !spec.includes('#integration-panel")).toHaveAttribute("inert"')
) {
  console.error("verify-shell-chrome-p19-s113: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s113_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p19-s113: ok");
