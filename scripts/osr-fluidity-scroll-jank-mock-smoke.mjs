#!/usr/bin/env node
/** CPF-3R-2 — scroll jank mock (CI + Mac repo). */
import { readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf3-fluidity-scroll-jank-fixture.json"), "utf8"),
);

execFileSync("node", [join(root, "scripts/verify-cpf3-fluidity-scroll-jank.mjs")], {
  stdio: "inherit",
  cwd: root,
});

if (fixture.jank_frame_budget_ms !== 33 || fixture.intel_max_jank_events !== 24) {
  console.error("osr-fluidity-scroll-jank-mock-smoke: FAIL fixture");
  process.exit(1);
}

const libRs = readFileSync(join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"), "utf8");
if (!libRs.includes("cpf3_scroll_jank_counts_over_budget_only")) {
  console.error("osr-fluidity-scroll-jank-mock-smoke: FAIL rust jank test");
  process.exit(1);
}

if (process.platform === "darwin") {
  execFileSync(
    "cargo",
    ["test", "-p", "explorer-desktop", "cpf3_scroll_jank", "--quiet"],
    { stdio: "inherit", cwd: root },
  );
}

console.log(`osr-fluidity-scroll-jank-mock-smoke: contract=${fixture.contract}`);
console.log(`jank_budget_ms=${fixture.jank_frame_budget_ms} max_60s=${fixture.intel_max_jank_events}`);
console.log("osr-fluidity-scroll-jank-mock-smoke: ok");