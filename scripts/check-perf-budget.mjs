#!/usr/bin/env node
import { readFileSync, existsSync } from "node:fs";

const path = "crates/lertiva-core/src/perf_budget.rs";
if (!existsSync(path)) {
  console.error("[perf-budget] missing perf_budget.rs");
  process.exit(1);
}
const src = readFileSync(path, "utf8");
for (const name of [
  "MAX_TABS_DEFAULT",
  "TAB_MEMORY_BUDGET_MB",
  "MAIN_THREAD_FRAME_BUDGET_MS",
  "OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS",
  "OSR_WHEEL_COALESCE_MS",
  "OSR_REFRESH_PAINT_BURST_TICKS",
  "OSR_REFRESH_PAINT_BURST_INTERVAL_MS",
  "OSR_JANK_FRAME_BUDGET_MS",
  "OSR_INTEL_SCROLL_JANK_MAX_PER_MIN",
  "OSR_FLUIDITY_ARM64_MIN_HZ",
]) {
  if (!src.includes(name)) {
    console.error(`[perf-budget] missing ${name}`);
    process.exit(1);
  }
}
console.log("[perf-budget] constants OK");
