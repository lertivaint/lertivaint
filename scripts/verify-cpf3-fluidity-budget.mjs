#!/usr/bin/env node
/** CPF-3 — Intel CPU-OSR akıcılık sabitleri ve smoke Hz alanı. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const mainJs = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/ui/main.js"),
  "utf8",
);
const perf = fs.readFileSync(
  path.join(root, "docs/PERFORMANCE_BUDGET.md"),
  "utf8",
);

if (!lib.includes("OSR_LIVE_ACTIVE_INTERVAL_MS: u32 = 16")) {
  errors.push("lib.rs: OSR_LIVE_ACTIVE_INTERVAL_MS must be 16");
}
if (!lib.includes("paint_tick_hz_estimate")) {
  errors.push("lib.rs: paint_tick_hz_estimate on smoke result missing");
}
if (!lib.includes("shell_osr_fluidity_status")) {
  errors.push("lib.rs: shell_osr_fluidity_status command missing");
}
if (!mainJs.includes("OSR_LIVE_ACTIVE_MS = 16")) {
  errors.push("main.js: OSR_LIVE_ACTIVE_MS must be 16");
}
if (!perf.includes("Intel Big Sur") || !perf.includes("CPF-3")) {
  errors.push("PERFORMANCE_BUDGET.md: Intel CPF-3 section missing");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-budget: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf3-fluidity-budget: ok");