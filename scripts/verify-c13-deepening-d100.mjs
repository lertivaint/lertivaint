#!/usr/bin/env node
/**
 * C13 ölçek D %100 — Sync/PWA derinlik (forge secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/SYNC_COMPETITOR_D100.md",
  "crates/lertiva-sync/src/sync_depth.rs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c13-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const lib = readFileSync("crates/lertiva-sync/src/lib.rs", "utf8");
for (const needle of [
  "D100_SYNC_SURFACES",
  "simulate_bidirectional_reading_list_sync",
  "cloud_sync_envelope_roundtrip",
  "sync_depth_host_status",
]) {
  if (!lib.includes(needle)) {
    console.error(`verify-c13-deepening-d100: lib missing ${needle}`);
    process.exit(1);
  }
}

const mainJs = readFileSync("apps/explorer-desktop/ui/main.js", "utf8");
if (!mainJs.includes("sync_depth_host_status")) {
  console.error("verify-c13-deepening-d100: UI must call sync_depth_host_status");
  process.exit(1);
}

execSync("node scripts/verify-c13-sync-competitor.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-sync c13_sync --quiet", { stdio: "inherit" });

console.log("verify-c13-deepening-d100: ok (ölçek D sync %100)");
