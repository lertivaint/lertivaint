#!/usr/bin/env node
/** ADR-470 F6 — region policy catalog. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const policyRs = path.join(root, "crates/lertiva-shell/src/search_region_policy.rs");
const euRs = path.join(root, "crates/lertiva-shell/src/search_eu_choice.rs");
const adr = path.join(root, "docs/adr/471-search-region-policy-eu-gate.md");
const indexHtml = path.join(root, "apps/explorer-desktop/ui/index.html");

if (!fs.existsSync(policyRs)) {
  console.error(`missing ${policyRs}`);
  process.exit(1);
}
if (!fs.existsSync(adr)) {
  console.error(`missing ${adr}`);
  process.exit(1);
}
if (!fs.existsSync(euRs)) {
  console.error(`missing ${euRs}`);
  process.exit(1);
}
const html = fs.readFileSync(indexHtml, "utf8");
if (!html.includes("chrome-eu-search-choice")) {
  console.error("index.html: EU search choice dialog missing");
  process.exit(1);
}
if (!html.includes("settings-eu-search-choice-hint")) {
  console.error("index.html: EU search choice settings hint missing");
  process.exit(1);
}
const chromeJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
if (!chromeJs.includes("syncEuSearchChoiceSettingsHint")) {
  console.error("shell-chrome.js: EU settings hint sync missing");
  process.exit(1);
}
if (!chromeJs.includes('opt.value === "duck_duck_go"')) {
  console.error("shell-chrome.js: EU engine select lock missing");
  process.exit(1);
}

const text = fs.readFileSync(policyRs, "utf8");
if (!text.includes("SEARCH_REGION_POLICY_CONTRACT")) {
  console.error("search_region_policy.rs: contract missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-shell search_region --quiet", {
  cwd: root,
  stdio: "inherit",
});
execSync("cargo test -p lertiva-shell search_eu_choice --quiet", {
  cwd: root,
  stdio: "inherit",
});

console.log("verify-search-provider-f6: ok");