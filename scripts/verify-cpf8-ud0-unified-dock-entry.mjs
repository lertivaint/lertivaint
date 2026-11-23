#!/usr/bin/env node
/** CPF-8 UD-0 — toolbar + F12 + Settings → tek dock girişi (%100). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-ud-unified-dock-entry-100-v1";
const errors = [];

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "CPF8_UNIFIED_DOCK_ENTRY_PLAN_CONTRACT",
      "cpf8_unified_dock_entry_in_app_percent",
      "cpf8_unified_dock_entry_signoff_ready",
      "CPF8_UNIFIED_DOCK_LEGACY_PERCENT",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    [
      "unified_dock_entry_in_app_percent",
      "unified_dock_signoff_ready",
      "CPF-8 Dock/F12 entry",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/main.js"),
    ["__lertivaMountPageDevToolsDock", "shell-page-devtools-toolbar", "cpf8UnifiedDockUd0"],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/index.html"),
    ["shell-page-devtools-toolbar", "devtools-unified-entry-hint"],
  ],
  [path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"), ["__lertivaMountPageDevToolsDock"]],
]) {
  const text = fs.readFileSync(file, "utf8");
  for (const needle of needles) {
    if (!text.includes(needle)) {
      errors.push(`${path.basename(file)}: missing ${needle}`);
    }
  }
}

const fx = fs.readFileSync(
  path.join(root, "testdata/devtools/cpf8-inspect-fixture.json"),
  "utf8",
);
if (!fx.includes(contract)) {
  errors.push(`cpf8-inspect-fixture.json: missing ${contract}`);
}

const plan = path.join(root, "docs/CPF8_UNIFIED_DOCK_ENTRY_100_PLAN.md");
if (!fs.existsSync(plan)) {
  errors.push("CPF8_UNIFIED_DOCK_ENTRY_100_PLAN.md missing");
}

if (errors.length) {
  console.error("verify-cpf8-ud0-unified-dock-entry: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_unified_dock_entry", {
  stdio: "inherit",
  cwd: root,
});

console.log(`verify-cpf8-ud0-unified-dock-entry: ok (${contract})`);

execSync("node scripts/verify-cpf8-sec0-security-product.mjs", {
  stdio: "inherit",
  cwd: root,
});