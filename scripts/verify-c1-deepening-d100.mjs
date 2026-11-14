#!/usr/bin/env node
/**
 * C1 ölçek D %100 — çekirdek / IPC / policy (forge secret yok).
 */
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/CORE_COMPETITOR_D100.md",
  "crates/lertiva-core/src/core_production.rs",
  "crates/lertiva-policy/src/lib.rs",
]) {
  if (!existsSync(p)) {
    console.error(`verify-c1-deepening-d100: missing ${p}`);
    process.exit(1);
  }
}

const policy = readFileSync("crates/lertiva-policy/src/lib.rs", "utf8");
for (const needle of [
  "c1_policy_depth_competitor_gate",
  "production_connect_allowed",
  "ReferrerPolicy",
  "FrameSrc",
]) {
  if (!policy.includes(needle)) {
    console.error(`verify-c1-deepening-d100: policy missing ${needle}`);
    process.exit(1);
  }
}

const ipc = readFileSync("crates/lertiva-core/src/ipc_codec.rs", "utf8");
if (!ipc.includes("decode_json_bounded") || !ipc.includes("MAX_IPC_JSON_BYTES")) {
  console.error("verify-c1-deepening-d100: ipc production decode");
  process.exit(1);
}

execSync("node scripts/verify-c1-core-competitor.mjs", { stdio: "inherit" });
execSync("node scripts/verify-b1-core-product.mjs", { stdio: "inherit" });
execSync("cargo test -p lertiva-core c1_core_depth_competitor_gate --quiet", {
  stdio: "inherit",
});
execSync("cargo test -p lertiva-policy c1_policy_depth_competitor_gate --quiet", {
  stdio: "inherit",
});

console.log("verify-c1-deepening-d100: ok (ölçek D çekirdek %100)");
