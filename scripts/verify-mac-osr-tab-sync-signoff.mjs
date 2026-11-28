#!/usr/bin/env node
/**
 * Mac OSR tab/viewport/input saha sign-off rubriği — Rust `evaluate_osr_tab_field_signoff` ile hizalı.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const fieldSignoffSh = path.join(
  root,
  "scripts/mac-explorer-osr-tab-field-signoff.sh",
);
if (!fs.existsSync(fieldSignoffSh)) {
  errors.push("scripts/mac-explorer-osr-tab-field-signoff.sh missing");
}
const shipGate = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-intel-daily-ship-gate.sh"),
  "utf8",
);
if (!shipGate.includes("mac-explorer-osr-tab-field-signoff.sh")) {
  errors.push("intel-daily-ship-gate: missing osr tab field signoff hook");
}

function evaluateOsrTabFieldSignoff(snap) {
  const failures = [];
  const notes = [];
  if (!snap.active_matches_committed) {
    failures.push("active_commit_mismatch");
  }
  if (snap.osr_full_shm_path && !snap.shm_matches_committed_tab) {
    failures.push("shm_tab_mismatch");
  }
  if (snap.last_input_accepted === false) {
    failures.push("input_rejected");
  }
  if (snap.input_matches_active === false) {
    failures.push("input_wrong_tab");
  }
  if (
    snap.last_input_accepted === true &&
    snap.last_input_post_paint_committed === false
  ) {
    failures.push("input_cef_paint_lag");
  }
  const live = Number(snap.live_frame_hz_estimate) || 0;
  const paint = Number(snap.paint_tick_hz_estimate) || 0;
  if (live > paint * 3 && live >= 10) {
    notes.push(
      "live_frame_hz ahead of paint_tick_hz (SHM cache blit; CEF commit may lag)",
    );
  }
  return { ready: failures.length === 0, failures, notes };
}

const libPath = path.join(
  root,
  "apps/explorer-desktop/src-tauri/src/lib.rs",
);
const lib = fs.readFileSync(libPath, "utf8");
if (!lib.includes('MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT: &str = "mac-osr-tab-sync-signoff-v1"')) {
  errors.push("lib.rs: MAC_OSR_TAB_SYNC_SIGNOFF_CONTRACT");
}
if (!lib.includes("fn evaluate_osr_tab_field_signoff")) {
  errors.push("lib.rs: evaluate_osr_tab_field_signoff");
}
if (!lib.includes("read_explorer_osr_input_diag_for_signoff")) {
  errors.push("lib.rs: read_explorer_osr_input_diag_for_signoff");
}
if (!lib.includes("d.tab_id == active_tab_id")) {
  errors.push("lib.rs: signoff input must match active_tab_id (cross-tab stale)");
}
if (!lib.includes("field_signoff_ready")) {
  errors.push("lib.rs: field_signoff_ready on ExplorerOsrTabSyncSnapshot");
}

const fixturePath = path.join(
  root,
  "testdata/osr/mac-osr-tab-sync-signoff.json",
);
const fixture = JSON.parse(fs.readFileSync(fixturePath, "utf8"));
if (fixture.contract !== "mac-osr-tab-sync-signoff-v1") {
  errors.push("fixture: contract mismatch");
}

for (const c of fixture.cases) {
  const result = evaluateOsrTabFieldSignoff(c.snapshot);
  if (result.ready !== c.expect_ready) {
    errors.push(
      `case ${c.id}: expect_ready=${c.expect_ready} got=${result.ready} failures=${result.failures.join(",")}`,
    );
  }
  if (c.expect_failures) {
    for (const code of c.expect_failures) {
      if (!result.failures.includes(code)) {
        errors.push(`case ${c.id}: missing failure ${code}`);
      }
    }
  }
  if (c.expect_notes_contains) {
    const hit = result.notes.some((n) => n.includes(c.expect_notes_contains));
    if (!hit) {
      errors.push(`case ${c.id}: expected note containing ${c.expect_notes_contains}`);
    }
  }
}

if (errors.length) {
  console.error("verify-mac-osr-tab-sync-signoff: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-mac-osr-tab-sync-signoff: ok");