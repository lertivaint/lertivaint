#!/usr/bin/env node
/** P31 / S149 — Option A inert manifest vs DOM + wave id. */
import { readFileSync } from "node:fs";
import { execSync } from "node:child_process";

const WAVE = "option-a-p19-p30";
const EXPECTED = [
  "main.viewport",
  "#integration-panel",
  "#nav-error",
  "#render-status",
  "#find-bar",
  "#bookmark-bar",
  "#download-shelf-toolbar",
  "#download-shelf",
  ".tab-strip",
  "#omnibox",
  "#omnibox-suggestions",
  "#nav-form-chrome",
  "#nav-form-actions",
  "#chrome-panels",
];

const chrome = readFileSync("apps/explorer-desktop/ui/shell-chrome.js", "utf8");
if (!chrome.includes(`CHROME_SIDE_PANEL_INERT_WAVE_ID = "${WAVE}"`)) {
  console.error("verify-shell-chrome-p31-option-a: wave id mismatch");
  process.exit(1);
}
for (const sel of EXPECTED) {
  if (!chrome.includes(`"${sel}"`) && !chrome.includes(`'${sel}'`)) {
    console.error(`verify-shell-chrome-p31-option-a: missing target ${sel}`);
    process.exit(1);
  }
}
const html = readFileSync("apps/explorer-desktop/ui/index.html", "utf8");
for (const sel of EXPECTED) {
  if (sel === "main.viewport") {
    if (!html.includes('class="viewport"') && !html.includes("<main")) {
      console.error("verify-shell-chrome-p31-option-a: html missing main.viewport");
      process.exit(1);
    }
    continue;
  }
  const id = sel.startsWith("#") ? sel.slice(1) : null;
  if (id && !html.includes(`id="${id}"`) && id !== "integration-panel") {
    if (sel === ".tab-strip" && html.includes('class="tab-strip"')) continue;
    console.error(`verify-shell-chrome-p31-option-a: html missing ${sel}`);
    process.exit(1);
  }
  if (sel === "#integration-panel" && !html.includes('id="integration-panel"')) process.exit(1);
}
const doc = readFileSync("docs/SHELL_CHROME_P31.md", "utf8");
if (!doc.includes(WAVE) || !doc.includes("**S148**")) {
  console.error("verify-shell-chrome-p31-option-a: doc incomplete");
  process.exit(1);
}
const spec = readFileSync("e2e/shell-keyboard-tour.spec.mjs", "utf8");
if (!spec.includes("P31 S149")) process.exit(1);
if (readFileSync("crates/lertiva-shell/src/lib.rs", "utf8").includes("option_a_inert_stub")) {
  process.exit(1);
}
execSync("cargo test -p lertiva-shell s148_ --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-shell s149_ --quiet", { stdio: "inherit" });
console.log("verify-shell-chrome-p31-option-a: ok");