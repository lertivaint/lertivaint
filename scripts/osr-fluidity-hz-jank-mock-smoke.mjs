#!/usr/bin/env node
/** CPF-3R-0 — Hz + jank kontratı (mock / CI). */
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf3-fluidity-hz-jank-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf3-fluidity-hz-jank-v1") {
  console.error("osr-fluidity-hz-jank-mock-smoke: FAIL contract");
  process.exit(1);
}

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-budget.mjs")], {
  stdio: "inherit",
  cwd: root,
});

const saturated = 25;
const hz = saturated / fixture.window_secs;
if (hz < fixture.intel_min_hz) {
  console.error("osr-fluidity-hz-jank-mock-smoke: FAIL hz math");
  process.exit(1);
}

const libRs = readFileSync(
  join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
if (!libRs.includes("osr_paint_tick_hz_intel_budget_met")) {
  console.error("osr-fluidity-hz-jank-mock-smoke: FAIL rust hz test");
  process.exit(1);
}

if (process.platform === "darwin") {
  execFileSync(
    "cargo",
    ["test", "-p", "explorer-desktop", "osr_paint_tick_hz_intel_budget_met", "--quiet"],
    { stdio: "inherit", cwd: root },
  );
}

const perf = readFileSync(join(root, "crates/lertiva-core/src/perf_budget.rs"), "utf8");
if (!perf.includes(`OSR_FRAME_SUBMIT_TO_PRESENT_BUDGET_MS: u32 = ${fixture.submit_to_present_budget_ms}`)) {
  console.error("osr-fluidity-hz-jank-mock-smoke: FAIL perf budget ms");
  process.exit(1);
}

console.log(`osr-fluidity-hz-jank-mock-smoke: contract=${fixture.contract}`);
console.log(`intel_min_hz=${fixture.intel_min_hz} window=${fixture.window_secs}s`);
console.log("osr-fluidity-hz-jank-mock-smoke: ok");