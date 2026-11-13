#!/usr/bin/env node
/**
 * C10 ölçek D %100 — uzantılar MV3 derinlik (forge secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/EXTENSIONS_COMPETITOR_D100.md",
  "crates/lertiva-extensions/src/extensions_depth.rs",
  "crates/lertiva-extensions/src/mvp_api.rs",
  "extensions/builtin/mvp-smoke/content-smoke.js",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c10-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const mvp = readFileSync("crates/lertiva-extensions/src/mvp_api.rs", "utf8");
for (const needle of [
  "D100_API_IDS",
  "load_mvp_smoke_extension_d100",
  "storage_sync_roundtrip",
  "runtime_send_message_stub",
  "tabs_send_message_stub",
  "content_script_ping_stub",
]) {
  if (!mvp.includes(needle)) {
    console.error(`verify-c10-deepening-d100: mvp_api missing ${needle}`);
    process.exit(1);
  }
}

const lib = readFileSync("crates/lertiva-extensions/src/lib.rs", "utf8");
if (
  !lib.includes("c10_extensions_depth_competitor_gate") ||
  !lib.includes("storage_sync_key")
) {
  console.error("verify-c10-deepening-d100: host status depth fields");
  process.exit(1);
}

execSync("node scripts/verify-c10-extensions-competitor.mjs", { stdio: "inherit" });
execSync(
  "cargo test -p lertiva-extensions c10_extensions_depth_competitor_gate --quiet",
  { stdio: "inherit" }
);

console.log("verify-c10-deepening-d100: ok (ölçek D uzantılar %100)");
