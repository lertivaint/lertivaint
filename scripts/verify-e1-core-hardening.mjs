#!/usr/bin/env node
import { existsSync, readFileSync } from "node:fs";
import { execSync } from "node:child_process";

for (const p of [
  "docs/adr/455-e1-core-hardening.md",
  "docs/TEST_COVERAGE.md",
  "scripts/run-fuzz-smoke.sh",
]) {
  if (!existsSync(p)) {
    console.error(`[e1] missing ${p}`);
    process.exit(1);
  }
}

const core = readFileSync("crates/lertiva-core/src/lib.rs", "utf8");
if (!core.includes("protocol_version_supported")) {
  console.error("[e1] IPC protocol_version_supported missing");
  process.exit(1);
}

const policy = readFileSync("crates/lertiva-net/tests/policy_integration.rs", "utf8");
if (!policy.includes("production_path_strict_site_policy_and_mixed_content")) {
  console.error("[e1] production policy integration test missing");
  process.exit(1);
}

execSync("cargo test -p lertiva-core ipc_codec --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-net --test policy_integration production_path --quiet", {
  stdio: "inherit",
});

console.log("[e1] OK");
