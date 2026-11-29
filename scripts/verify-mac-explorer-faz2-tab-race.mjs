#!/usr/bin/env node
/** Faz 2 — tab race field protocol + fixture (repo kapısı). */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";
import { execSync } from "node:child_process";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-explorer-faz2-tab-race-v1";
const errors = [];

const script = path.join(root, "scripts/mac-explorer-faz2-tab-race-field.sh");
if (!fs.existsSync(script)) {
  errors.push("missing mac-explorer-faz2-tab-race-field.sh");
} else {
  const body = fs.readFileSync(script, "utf8");
  for (const needle of [contract, "BEGIN_AGENT_FAZ2_REPORT", "END_AGENT_FAZ2_REPORT", "--check"]) {
    if (!body.includes(needle)) errors.push(`faz2 script missing ${needle}`);
  }
}

const fixturePath = path.join(root, "testdata/osr/mac-explorer-faz2-tab-race-fixture.json");
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== contract) {
  errors.push("faz2 fixture contract mismatch");
}
if (!Array.isArray(fixture.scenarios) || fixture.scenarios.length < 8) {
  errors.push("faz2 fixture needs >= 8 scenarios (S7 sign-off + S8 multi-window)");
}

const ops = path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md");
if (!fs.readFileSync(ops, "utf8").includes("mac-explorer-faz2-tab-race-field.sh")) {
  errors.push("MAC_EXPLORER_OPERATIONS.md: Faz 2 tab race");
}

const osrDoc = path.join(root, "docs/osr-three-layer-tab-sync.md");
if (!fs.readFileSync(osrDoc, "utf8").includes("üç katman")) {
  errors.push("osr-three-layer-tab-sync.md reference");
}

const signoffFixture = path.join(root, "testdata/osr/mac-osr-tab-sync-signoff.json");
const signoff = JSON.parse(fs.readFileSync(signoffFixture, "utf8"));
const wrongTab = signoff.cases.find((c) => c.id === "fail_input_wrong_tab");
if (!wrongTab) {
  errors.push("mac-osr-tab-sync-signoff.json: missing fail_input_wrong_tab (Faz 2)");
}

if (errors.length) {
  console.error("verify-mac-explorer-faz2-tab-race: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}

execSync("node scripts/verify-mac-osr-tab-sync-signoff.mjs", { cwd: root, stdio: "pipe" });

console.log(`verify-mac-explorer-faz2-tab-race: ok (${contract})`);