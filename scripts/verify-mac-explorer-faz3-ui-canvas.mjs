#!/usr/bin/env node
/** Faz 3 — UI canvas field protocol (repo kapısı). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-faz3-ui-canvas-v1";
const errors = [];

const script = path.join(root, "scripts/mac-explorer-faz3-ui-canvas-field.sh");
if (!fs.existsSync(script)) {
  errors.push("missing mac-explorer-faz3-ui-canvas-field.sh");
} else {
  const body = fs.readFileSync(script, "utf8");
  for (const needle of [contract, "BEGIN_AGENT_FAZ3_REPORT", "explorer-osr-last-nav.json"]) {
    if (!body.includes(needle)) errors.push(`faz3 script missing ${needle}`);
  }
}

const fixturePath = path.join(root, "testdata/osr/mac-explorer-faz3-ui-canvas-fixture.json");
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== contract) {
  errors.push("faz3 fixture contract mismatch");
}
if (!Array.isArray(fixture.scenarios) || fixture.scenarios.length < 5) {
  errors.push("faz3 fixture needs >= 5 scenarios");
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (!fs.readFileSync(ops, "utf8").includes("mac-explorer-faz3-ui-canvas-field.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: Faz 3");
}

const guiSmoke = path.join(root, "scripts/mac-explorer-app-gui-osr-smoke.sh");
if (!fs.readFileSync(guiSmoke, "utf8").includes("LERTIVAINT_INTEL_GUI_SMOKE_CHAIN_ONLY")) {
  errors.push("gui-osr-smoke: Intel chain-only waiver");
}

const css = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/product-premium.css"),
  "utf8",
);
if (!css.includes("#osr-stage:not(.hidden)")) {
  errors.push("product-premium.css: osr-stage viewport rules");
}

const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
if (!mainJs.includes("osrSurfaceVisible")) {
  errors.push("main.js: osrSurfaceVisible smoke hook");
}

if (errors.length) {
  console.error("verify-mac-explorer-faz3-ui-canvas: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

console.log(`verify-mac-explorer-faz3-ui-canvas: ok (${contract})`);