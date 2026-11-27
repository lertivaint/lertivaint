#!/usr/bin/env node
/** CPF-8 CN-0…CN-4 — page Console rubric + panel=console. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-cn-page-console-100-v1";
const errors = [];

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "cpf8_page_console_status",
      "CPF8_CONSOLE_IN_APP_LEGACY_PERCENT",
      "panel=console",
      "cpf8_page_console_rubric",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    ["shell_page_console_frontend", "console_competitor_ux_percent"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-page-devtools-shortcuts.js"),
    ["__lertivaTryPageConsoleShortcut"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-shortcut-dispatch.js"),
    ['lower === "j"', "__lertivaTryPageConsoleShortcut"],
  ],
  [path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"), ["devtools-dock-console"]],
  [path.join(root, "docs/CPF8_PAGE_CONSOLE_100_PLAN.md"), ["cpf8-page-console-100-plan-v1"]],
]) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) {
      errors.push(`${path.basename(file)}: missing ${needle}`);
    }
  }
}

const fx = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/devtools/cpf8-inspect-fixture.json"), "utf8"),
);
if (fx.console_smoke_contract !== contract) {
  errors.push("inspect fixture console_smoke_contract mismatch");
}

if (errors.length) {
  console.error("verify-cpf8-cn0-console-rubric: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_page_console", { stdio: "inherit", cwd: root });

console.log(`verify-cpf8-cn0-console-rubric: ok (${contract})`);

execSync("node scripts/verify-cpf8-sb0-sources-rubric.mjs", { stdio: "inherit", cwd: root });