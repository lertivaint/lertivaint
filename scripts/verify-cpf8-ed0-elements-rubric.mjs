#!/usr/bin/env node
/** CPF-8 ED-0 — Elements/DOM rubrik kontratı (motor vs in-app vs rakip UX). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-elements-dom-100-plan-v1";
const errors = [];

const planPath = path.join(root, "docs/CPF8_ELEMENTS_DOM_100_PLAN.md");
if (!fs.existsSync(planPath)) {
  errors.push("missing docs/CPF8_ELEMENTS_DOM_100_PLAN.md");
} else {
  const plan = fs.readFileSync(planPath, "utf8");
  if (!plan.includes(contract)) {
    errors.push(`plan doc: missing contract ${contract}`);
  }
  for (const phase of ["ED-0", "ED-1", "ED-2", "ED-3", "ED-4"]) {
    if (!plan.includes(phase)) {
      errors.push(`plan doc: missing phase ${phase}`);
    }
  }
}

const devtoolsRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/devtools.rs"),
  "utf8",
);
const requiredCore = [
  "cpf8_elements_dom_status",
  "cpf8_elements_competitor_ux_percent",
  "cpf8_page_inspector_in_app_ready",
  "CPF8_ELEMENTS_IN_APP_BASELINE_PERCENT",
  "cpf8_elements_ed0_rubric",
];
for (const needle of requiredCore) {
  if (!devtoolsRs.includes(needle)) {
    errors.push(`devtools.rs: missing ${needle}`);
  }
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const needle of [
  "elements_competitor_ux_percent",
  "elements_in_app_percent",
  "page_inspector_in_app_ready",
  "cpf8-elements-external-attach",
  "CPF-8 Elements/DOM",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const shellChrome = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-chrome.js"),
  "utf8",
);
for (const needle of [
  "cpf8DevToolsElementsDomLine",
  "dataset.cpf8ElementsDomEd0",
  "elements=",
  "in_app=",
]) {
  if (!shellChrome.includes(needle)) {
    errors.push(`shell-chrome.js: missing ${needle}`);
  }
}

const competitorUx = path.join(root, "docs/COMPETITOR_UX_100_PHASED_PLAN.md");
if (fs.existsSync(competitorUx)) {
  const text = fs.readFileSync(competitorUx, "utf8");
  if (!text.includes("CPF8_ELEMENTS_DOM_100_PLAN")) {
    errors.push("COMPETITOR_UX_100_PHASED_PLAN.md: CPF8_ELEMENTS_DOM link missing");
  }
}

const cpf8_100 = path.join(root, "docs/CPF8_DEVTOOLS_100.md");
if (fs.existsSync(cpf8_100)) {
  const text = fs.readFileSync(cpf8_100, "utf8");
  if (!text.includes("elements_competitor_ux_percent")) {
    errors.push("CPF8_DEVTOOLS_100.md: elements rubric fields missing");
  }
}

if (errors.length) {
  console.error("verify-cpf8-ed0-elements-rubric: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_elements_ed0_rubric", {
  stdio: "inherit",
  cwd: root,
});

execSync("node scripts/verify-cpf8-ed1-page-inspector.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-ed0-elements-rubric: ok (${contract})`);