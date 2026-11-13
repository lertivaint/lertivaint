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
  "IPC_DECODE_BUDGET_US",
  "NAVIGATION_COMMIT_BUDGET_MS",
  "POLICY_EVAL_BUDGET_US",
  "c1_perf_budget_competitor_gate",
]) {
  if (!src.includes(name)) {
    console.error(`[perf-budget] missing ${name}`);
    process.exit(1);
  }
}
console.log("[perf-budget] constants OK");
