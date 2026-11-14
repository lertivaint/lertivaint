#!/usr/bin/env node
/**
 * C1 — policy + net coverage smoke and lertiva-core competitor/IPC gates.
 */
import { execSync } from "node:child_process";

console.log("[c1-coverage] lertiva-policy min 90% (policy.rs)");
execSync("bash scripts/run-coverage-smoke.sh", { stdio: "inherit" });

console.log("[c1-coverage] lertiva-net min 85%");
try {
  execSync("cargo llvm-cov --version", { stdio: "pipe" });
} catch {
  execSync("cargo install cargo-llvm-cov --locked", { stdio: "inherit" });
}
execSync("cargo llvm-cov -p lertiva-net --fail-under-lines 85 --summary-only", {
  stdio: "inherit",
});

console.log("[c1-coverage] lertiva-core competitor + IPC gates");
execSync("cargo test -p lertiva-core c1_core_competitor_gate --quiet", { stdio: "inherit" });
execSync("cargo test -p lertiva-core ipc_codec --quiet", { stdio: "inherit" });

console.log("run-coverage-smoke-c1: ok");