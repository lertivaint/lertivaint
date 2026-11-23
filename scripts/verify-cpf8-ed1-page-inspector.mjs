#!/usr/bin/env node
/** CPF-8 ED-1 — in-app page Elements inspector (shell_open_page_devtools). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-ed1-page-inspector-v1";
const errors = [];

const planPath = path.join(root, "docs/CPF8_ELEMENTS_DOM_100_PLAN.md");
if (fs.existsSync(planPath)) {
  const plan = fs.readFileSync(planPath, "utf8");
  if (!plan.includes("shell_open_page_devtools")) {
    errors.push("CPF8_ELEMENTS_DOM plan: shell_open_page_devtools missing");
  }
}

const devtoolsRs = fs.readFileSync(
  path.join(root, "crates/lertiva-core/src/devtools.rs"),
  "utf8",
);
for (const needle of [
  "page_inspector_frontend_view",
  "inspector_frontend_url",
  "CPF8_ELEMENTS_IN_APP_ED1_PERCENT",
  "parse_devtools_cdp_targets",
  "cpf8_page_inspector_cdp_fixture",
]) {
  if (!devtoolsRs.includes(needle)) {
    errors.push(`devtools.rs: missing ${needle}`);
  }
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const needle of [
  "fn shell_open_page_devtools",
  "fetch_devtools_json_list",
  "PAGE_DEVTOOLS_WINDOW_LABEL",
  "page-devtools",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

const caps = path.join(root, "apps/explorer-desktop/src-tauri/capabilities/default.json");
if (fs.existsSync(caps)) {
  const text = fs.readFileSync(caps, "utf8");
  if (!text.includes("page-devtools")) {
    errors.push("capabilities/default.json: page-devtools window missing");
  }
}

const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const dockJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"),
  "utf8",
);
const indexHtml = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/index.html"),
  "utf8",
);
const pageDevtoolsWiring = `${mainJs}\n${dockJs}`;
if (!pageDevtoolsWiring.includes("shell_open_page_devtools")) {
  errors.push("shell UI: shell_open_page_devtools missing (main.js or shell-devtools-dock.js)");
}
if (!indexHtml.includes("devtools-open-page")) {
  errors.push("index.html: devtools-open-page button missing");
}

const fixture = path.join(root, "testdata/devtools/cpf8-cdp-targets-fixture.json");
if (!fs.existsSync(fixture)) {
  errors.push("testdata/devtools/cpf8-cdp-targets-fixture.json missing");
}

if (errors.length) {
  console.error("verify-cpf8-ed1-page-inspector: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_page_inspector", {
  stdio: "inherit",
  cwd: root,
});

execSync("node scripts/verify-cpf8-ed2-devtools-dock.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-ed1-page-inspector: ok (${contract})`);