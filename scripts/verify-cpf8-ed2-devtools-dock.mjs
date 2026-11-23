#!/usr/bin/env node
/** CPF-8 ED-2 — docked page Elements inspector (split viewport). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-ed2-devtools-dock-v1";
const errors = [];

const plan = path.join(root, "docs/CPF8_ELEMENTS_DOM_100_PLAN.md");
if (fs.existsSync(plan)) {
  const text = fs.readFileSync(plan, "utf8");
  if (!text.includes("ED-2")) {
    errors.push("CPF8_ELEMENTS_DOM plan: ED-2 section missing");
  }
}

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    ["CPF8_ELEMENTS_IN_APP_ED2_DOCK_PERCENT", "cpf8_page_inspector_dock_ready"],
  ],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    ["fn shell_page_devtools_frontend", "page_inspector_dock_ready"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"),
    ["devtools-dock", "cpf8ElementsDockEd2", "shell_page_devtools_frontend"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/index.html"),
    ["id=\"devtools-dock\"", "viewport-page", "devtools-dock-page"],
  ],
  [path.join(root, "apps/explorer-desktop/ui/main.js"), ["initDevToolsDock"]],
  [path.join(root, "apps/explorer-desktop/ui/styles.css"), [".devtools-dock", ".viewport-page"]],
]) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) {
      errors.push(`${path.basename(file)}: missing ${needle}`);
    }
  }
}

if (errors.length) {
  console.error("verify-cpf8-ed2-devtools-dock: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_elements_ed0", { stdio: "inherit", cwd: root });

execSync("node scripts/verify-cpf8-ed3-elements-dom-smoke.mjs", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-ed2-devtools-dock: ok (${contract})`);