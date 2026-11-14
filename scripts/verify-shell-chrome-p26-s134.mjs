#!/usr/bin/env node
/**
 * Chrome P26 S134 — download shelf inert keyboard tour.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P26.md", "utf8");
if (!doc.includes("**S134**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p26-s134: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_download_shelf_tour_stub")) {
  console.error("verify-shell-chrome-p26-s134: inert_download_shelf_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P26 S134") || !spec.includes("shell-settings-panel")) {
  console.error("verify-shell-chrome-p26-s134: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s134_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p26-s134: ok");