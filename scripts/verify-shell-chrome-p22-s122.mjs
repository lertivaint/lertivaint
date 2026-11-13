#!/usr/bin/env node
/**
 * Chrome P22 S122 — inert status regions keyboard tour.
 */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const doc = readFileSync("docs/SHELL_CHROME_P22.md", "utf8");
if (!doc.includes("**S122**") || !doc.includes("persist v39")) {
  console.error("verify-shell-chrome-p22-s122: doc incomplete");
  process.exit(1);
}

const lib = readFileSync("crates/lertiva-shell/src/lib.rs", "utf8");
if (lib.includes("inert_status_tour_stub")) {
  console.error("verify-shell-chrome-p22-s122: inert_status_tour_stub forbidden");
  process.exit(1);
}

const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P22 S122") || !spec.includes("#nav-error")) {
  console.error("verify-shell-chrome-p22-s122: tour spec incomplete");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell s122_ --quiet", { stdio: "inherit" });

console.log("verify-shell-chrome-p22-s122: ok");
