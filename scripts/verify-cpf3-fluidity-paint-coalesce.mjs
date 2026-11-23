#!/usr/bin/env node
/** CPF-3R-1 — paint burst + wheel coalesce production gates. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const fixture = JSON.parse(
  fs.readFileSync(path.join(root, "testdata/osr/cpf3-fluidity-paint-coalesce-fixture.json"), "utf8"),
);

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
const perf = fs.readFileSync(path.join(root, "crates/lertiva-core/src/perf_budget.rs"), "utf8");
const parity = fs.readFileSync(path.join(root, "docs/EXPLORER_OSR_COMPETITOR_PARITY.md"), "utf8");

for (const [name, val] of [
  ["OSR_WHEEL_COALESCE_MS", fixture.wheel_coalesce_ms],
  ["OSR_REFRESH_PAINT_BURST_TICKS", fixture.refresh_paint_burst_ticks],
  ["OSR_REFRESH_PAINT_BURST_INTERVAL_MS", fixture.refresh_paint_burst_interval_ms],
]) {
  const mainPat = `const ${name} = ${val}`;
  if (!mainJs.includes(mainPat)) {
    errors.push(`main.js: ${mainPat}`);
  }
  if (!perf.includes(`pub const ${name}: u32 = ${val}`)) {
    errors.push(`perf_budget.rs: ${name}`);
  }
}

for (const needle of [
  "scheduleOsrPaintAfterInput",
  'payload.kind === "wheel"',
  "scheduleOsrPaintAfterInput();",
  "startOsrRefreshPaintBurst",
  "OSR_WHEEL_COALESCE_MS",
  "enableOsrFluidityProductionCoalesce",
  "enableOsrProductionFluidity",
  "cpf3-fluidity-boot-paint-defer-v1",
  "osrFluidityCoalesceEnabled",
]) {
  if (!mainJs.includes(needle)) {
    errors.push(`main.js: missing ${needle}`);
  }
}

if (!lib.includes("CPF3_FLUIDITY_PAINT_COALESCE_CONTRACT")) {
  errors.push("lib.rs: CPF3_FLUIDITY_PAINT_COALESCE_CONTRACT");
}
if (!lib.includes("wheel_coalesce_ms")) {
  errors.push("lib.rs: shell_osr_fluidity_status wheel_coalesce_ms");
}
if (!lib.includes("production_coalesce_ready")) {
  errors.push("lib.rs: production_coalesce_ready");
}

if (!parity.includes("scheduleOsrPaintAfterInput")) {
  errors.push("EXPLORER_OSR_COMPETITOR_PARITY.md: wheel coalesce doc");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-paint-coalesce: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf3-fluidity-paint-coalesce: ok");