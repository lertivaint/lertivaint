#!/usr/bin/env node
/** P19 — Mac OSR P0–P18 saha program kaydı repo kapısı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const contract = "mac-osr-field-program-record-p19-v1";
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!lib.includes("MAC_OSR_FIELD_PROGRAM_RECORD_CONTRACT") || !lib.includes(contract)) {
  errors.push("lib.rs: MAC_OSR_FIELD_PROGRAM_RECORD_CONTRACT");
}
if (!lib.includes("explorer-osr-three-layer-program-record-last.json")) {
  errors.push("lib.rs: support_export explorer-osr-three-layer-program-record-last.json");
}

const recordSh = path.join(root, "scripts/mac-explorer-osr-field-program-record.sh");
if (!fs.existsSync(recordSh)) {
  errors.push("mac-explorer-osr-field-program-record.sh missing");
} else {
  const recordBody = fs.readFileSync(recordSh, "utf8");
  if (!recordBody.includes("TAB_SYNC_STAMP") || !recordBody.includes("mac-osr-tab-sync-signoff.ok")) {
    errors.push("field-program-record: P4 tab-sync stamp prerequisite");
  }
  if (!recordBody.includes("THREE_LAYER_STAMP") || !recordBody.includes("mac-osr-three-layer-program-signoff.ok")) {
    errors.push("field-program-record: P18 three-layer stamp output");
  }
}

const holistic = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-osr-three-layer-program-signoff.sh"),
  "utf8",
);
if (!holistic.includes("mac-explorer-osr-field-program-record.sh")) {
  errors.push("three-layer-program-signoff: P19 record hook (--mac-field)");
}

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/osr/mac-osr-field-program-record-fixture.json"),
    "utf8",
  ),
);
if (fixture.contract !== contract) {
  errors.push("fixture: contract");
}
if (fixture.record.field_completeness_percent !== 100) {
  errors.push("fixture: field_completeness_percent");
}
if (fixture.record.three_layer_program_signoff_contract !== "mac-osr-three-layer-program-signoff-p18-v1") {
  errors.push("fixture: three_layer_program_signoff_contract");
}

const paste = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-paste-report.sh"),
  "utf8",
);
if (!paste.includes("explorer-osr-three-layer-program-record-last.json")) {
  errors.push("intel-paste-report: three-layer program record");
}

const doc = fs.readFileSync(
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  "utf8",
);
if (!doc.includes("P19")) {
  errors.push("osr-three-layer-tab-sync.md: P19");
}

const shipLock = fs.readFileSync(path.join(root, "scripts/cpf0-ship-lock-verify.sh"), "utf8");
if (!shipLock.includes("verify-mac-osr-field-program-record.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: P19 verify");
}

if (errors.length) {
  console.error("verify-mac-osr-field-program-record: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log(`verify-mac-osr-field-program-record: ok (${contract})`);