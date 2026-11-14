#!/usr/bin/env node
/** Chrome P27 S137 — omnibox + tab strip inert keyboard tour (three panels). */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P27.md", "utf8");
if (!doc.includes("**S137**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p27-s137: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_omnibox_tour_stub")) {
  console.error("verify-shell-chrome-p27-s137: inert_omnibox_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P27 S137") || !spec.includes("shell-settings-panel")) {
  console.error("verify-shell-chrome-p27-s137: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s137_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p27-s137: ok");