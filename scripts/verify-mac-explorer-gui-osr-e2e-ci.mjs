#!/usr/bin/env node
/** Mac GUI OSR E2E — GHA workflow + smoke script repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-gui-osr-e2e-ci-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes(`MAC_EXPLORER_GUI_OSR_E2E_CI_CONTRACT: &str = "${contract}"`)) {
  errors.push("lib.rs: MAC_EXPLORER_GUI_OSR_E2E_CI_CONTRACT");
}

const workflow = fs.readFileSync(
  path.join(root, ".github/workflows/mac-osr-parity-matrix.yml"),
  "utf8",
);
for (const needle of [
  "mac-explorer-app-gui-osr-smoke.sh",
  "mac-explorer-osr-parity-matrix.sh",
  "LERTIVAINT_SKIP_GUI_SMOKE",
]) {
  if (!workflow.includes(needle)) {
    errors.push(`mac-osr-parity-matrix.yml: missing ${needle}`);
  }
}

const guiSmoke = path.join(root, "scripts/mac-explorer-app-gui-osr-smoke.sh");
if (!fs.existsSync(guiSmoke)) {
  errors.push("mac-explorer-app-gui-osr-smoke.sh missing");
} else if (!fs.readFileSync(guiSmoke, "utf8").includes("LERTIVAINT_EXPLORER_OSR_GUI_SMOKE")) {
  errors.push("gui-osr-smoke.sh: GUI smoke env gate");
}

const e2eSmoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-app-osr-e2e-smoke.sh"),
  "utf8",
);
if (!e2eSmoke.includes("mac-explorer-app-gui-osr-smoke.sh")) {
  errors.push("app-osr-e2e-smoke.sh: gui smoke hook");
}

if (errors.length) {
  console.error("verify-mac-explorer-gui-osr-e2e-ci: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-explorer-gui-osr-e2e-ci: ok (${contract})`);