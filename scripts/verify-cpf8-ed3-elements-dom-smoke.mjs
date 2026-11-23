#!/usr/bin/env node
/** CPF-8 ED-3 — shadow/iframe DOM smoke + inspect depth rubric. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-ed3-elements-dom-smoke-v1";
const errors = [];

const inspectJson = path.join(root, "testdata/devtools/cpf8-inspect-fixture.json");
const smokeHtml = path.join(
  root,
  "apps/explorer-desktop/ui/fixtures/cpf8-dom-inspect-smoke.html",
);
if (!fs.existsSync(smokeHtml)) {
  errors.push("fixtures/cpf8-dom-inspect-smoke.html missing");
}
if (fs.existsSync(inspectJson)) {
  const fx = JSON.parse(fs.readFileSync(inspectJson, "utf8"));
  if (fx.dom_smoke_contract !== contract) {
    errors.push(`inspect fixture contract expected ${contract}`);
  }
  for (const key of [
    "local_smoke_relative_path",
    "shadow_host_selector",
    "shadow_inner_selector",
    "iframe_selector",
    "inspect_mode_hint",
  ]) {
    if (!fx[key]) errors.push(`cpf8-inspect-fixture.json missing ${key}`);
  }
} else {
  errors.push("testdata/devtools/cpf8-inspect-fixture.json missing");
}

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "CPF8_ELEMENTS_IN_APP_ED3_DEPTH_PERCENT",
      "cpf8_page_inspector_depth_ready",
      "cpf8_inspect_dom_smoke_fixture_ready",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"),
    ["devtools-dock-smoke-fixture", "cpf8ElementsDomEd3", "openSmokeFixture"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/index.html"),
    ["devtools-dom-smoke-fixture", "devtools-dock-smoke-fixture"],
  ],
  [path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"), ["page_inspector_depth_ready"]],
]) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) {
      errors.push(`${path.basename(file)}: missing ${needle}`);
    }
  }
}

const plan = path.join(root, "docs/CPF8_ELEMENTS_DOM_100_PLAN.md");
if (fs.existsSync(plan) && !fs.readFileSync(plan, "utf8").includes("ED-3")) {
  errors.push("CPF8_ELEMENTS_DOM plan: ED-3 section missing");
}

if (errors.length) {
  console.error("verify-cpf8-ed3-elements-dom-smoke: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_elements_ed0", {
  stdio: "inherit",
  cwd: root,
});
execSync("cargo test -p lertiva-core cpf8_inspect_fixture", {
  stdio: "inherit",
  cwd: root,
});

execSync("node scripts/verify-cpf8-ed4-elements-shortcut.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-ed3-elements-dom-smoke: ok (${contract})`);