#!/usr/bin/env node
/**
 * R1–R2: kullanıcı görünür rakip UX — entegrasyonlar kapalı, yeni sekme dashboard, plan var.
 */
import { readFileSync } from "node:fs";

const root = process.cwd();
const errors = [];

function read(rel) {
  return readFileSync(`${root}/${rel}`, "utf8");
}

const index = read("apps/explorer-desktop/ui/index.html");
if (!index.includes('id="integrations-drawer"')) {
  errors.push("integrations-drawer missing");
}
if (index.includes('extensions-panel" class="devtools-panel extensions-panel" open')) {
  errors.push("extensions-panel should not default open");
}
if (!index.includes('id="engine-gate-banner"')) {
  errors.push("engine-gate-banner missing");
}

const start = read("apps/explorer-desktop/ui/start.html");
for (const id of ["start-search", "world-clocks", "pomo-display", "task-input"]) {
  if (!start.includes(`id="${id}"`)) errors.push(`start.html missing ${id}`);
}

const cargo = read("apps/explorer-desktop/src-tauri/Cargo.toml");
if (!/^version\s*=\s*"0\.0\.9"/m.test(cargo)) {
  errors.push("Cargo.toml should be 0.0.9 for R1–R2 wave");
}

try {
  read("docs/REAL_COMPETITOR_MASTER_WAVES.md");
} catch {
  errors.push("REAL_COMPETITOR_MASTER_WAVES.md missing");
}

if (errors.length) {
  console.error("verify-real-competitor-ux: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-real-competitor-ux: ok (R1 drawer + R2 start dashboard + 0.0.9)");