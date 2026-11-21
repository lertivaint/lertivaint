#!/usr/bin/env node
/** CPF-3R-2 — Intel scroll jank measurement gates. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf3-fluidity-scroll-jank-fixture.json"), "utf8"),
);

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const perf = fs.readFileSync(path.join(root, "crates/lertiva-core/src/perf_budget.rs"), "utf8");

if (fixture.contract !== "cpf3-fluidity-scroll-jank-v1") {
  errors.push("fixture: contract");
}

for (const [name, val] of [
  ["OSR_JANK_FRAME_BUDGET_MS", fixture.jank_frame_budget_ms],
]) {
  const mainPat = `const ${name} = ${val}`;
  if (!mainJs.includes(mainPat)) {
    errors.push(`main.js: ${mainPat}`);
  }
  if (!perf.includes(`pub const ${name}: u32 = ${val}`)) {
    errors.push(`perf_budget.rs: ${name}`);
  }
}

if (!perf.includes(`OSR_INTEL_SCROLL_JANK_MAX_PER_MIN: u32 = ${fixture.intel_max_jank_events}`)) {
  errors.push("perf_budget.rs: intel max jank");
}

for (const needle of [
  "reportWheelScrollJankSample",
  "shell_osr_scroll_jank_sample",
  "scheduleOsrPaintAfterInput",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

for (const needle of [
  "CPF3_FLUIDITY_SCROLL_JANK_CONTRACT",
  "shell_osr_scroll_jank_sample",
  "scroll_jank_count_60s",
  "scroll_jank_within_budget",
  "record_osr_scroll_jank_sample",
]) {
  if (!lib.includes(needle)) {
    errors.push(`lib.rs: missing ${needle}`);
  }
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-scroll-jank: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf3-fluidity-scroll-jank: ok");