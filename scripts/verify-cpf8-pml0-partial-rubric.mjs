#!/usr/bin/env node
/** CPF-8 PML-0…PML-4 — partial Performance/Memory/Lighthouse rubric. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "cpf8-pml-partial-plan-v1";
const smokeContract = "cpf8-pml-partial-v1";
const errors = [];

for (const [file, needles] of [
  [
    path.join(root, "crates/lertiva-core/src/devtools.rs"),
    [
      "cpf8_pml_partial_status",
      "CPF8_PML_IN_APP_LEGACY_PERCENT",
      "CPF8_PML_COMPETITOR_UX_COMPLETE_PERCENT",
      "panel=performance",
      "full_parity_targeted",
      "cpf8_pml_partial_rubric",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
    [
      "shell_page_performance_frontend",
      "shell_page_lighthouse_frontend",
      "lighthouse_embedded_panel_ready",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-page-devtools-shortcuts.js"),
    [
      "__lertivaTryPagePerformanceShortcut",
      "__lertivaTryPageMemoryShortcut",
      "__lertivaTryPageLighthouseShortcut",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-shortcut-dispatch.js"),
    [
      'lower === "p"',
      'lower === "m"',
      'lower === "l"',
      "__lertivaTryPagePerformanceShortcut",
      "__lertivaTryPageMemoryShortcut",
      "__lertivaTryPageLighthouseShortcut",
    ],
  ],
  [
    path.join(root, "apps/explorer-desktop/ui/shell-devtools-dock.js"),
    ["devtools-dock-performance", "devtools-dock-memory", "devtools-dock-lighthouse"],
  ],
  [path.join(root, "docs/CPF8_PML_PARTIAL_PLAN.md"), ["cpf8-pml-partial-plan-v1"]],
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
if (fx.pml_smoke_contract !== smokeContract) {
  errors.push("inspect fixture pml_smoke_contract mismatch");
}
for (const key of [
  "performance_measure_marker",
  "memory_heap_marker",
  "lighthouse_remote_marker",
  "lighthouse_embedded_marker",
]) {
  if (!fx[key]) errors.push(`inspect fixture ${key} missing`);
}

if (errors.length) {
  console.error("verify-cpf8-pml0-partial-rubric: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("cargo test -p lertiva-core cpf8_pml_partial", { stdio: "inherit", cwd: root });

console.log(`verify-cpf8-pml0-partial-rubric: ok (${contract})`);

execSync("node scripts/verify-cpf8-pml1-remeasure.mjs", { stdio: "inherit", cwd: root });