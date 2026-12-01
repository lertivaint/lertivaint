#!/usr/bin/env node
import { execSync } from "node:child_process";
import { existsSync } from "node:fs";

if (existsSync("Cargo.toml")) {
  execSync("cargo build -p explorer-renderer", { stdio: "inherit" });
  execSync(
    "cargo test --workspace --exclude explorer-desktop",
    { stdio: "inherit" }
  );
  console.log("[test] Rust workspace tests OK");
  execSync("node scripts/smoke-integration-mock.mjs", { stdio: "inherit" });
  execSync("node scripts/smoke-integration-production.mjs", { stdio: "inherit" });
  execSync("node scripts/smoke-integration-production-profiles.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-resolve-cef-macos-download.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-cef-capi-headers.mjs", {
    stdio: "inherit",
    env: { ...process.env, LERTIVAINT_CEF_OPTIONAL: "1" },
  });
  execSync("node scripts/verify-r3-cef-ready.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-search-provider-program.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-mac-osr-tab-sync-signoff.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-mac-osr-daily-driver-signoff-chain.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-program-signoff.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-mac-osr-ship-lock-integration.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-intel-field-bridge.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-runtime-probe.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-daily-driver-program-complete.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-same-site-multi-tab.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-ui-paint-guard.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-committed-tab-telemetry.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-multi-window-routing.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-input-cef-lag.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-renderer-mutex-scope.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-gui-osr-e2e-ci.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-nav-ipc-recovery.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-deferred-plan-queue.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-daily-driver-holistic-wave.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-tab-sync-program-complete.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-three-layer-program-signoff.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-field-program-record.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-intel-paste-program-bridge.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-program-signoff-chain.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-strict-three-layer-gate.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-repo-program-closure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-shell-chrome-program-repo.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-pre-ship-program-closure.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-osr-holistic-program-complete.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-madde1-three-layer-100.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-madde2-tab-race-100.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-madde3-fluidity-truth-100.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-madde4-distribution-wave-100.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-madde5-nav-meta-guard-100.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-intel-phase-next.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-mac-explorer-intel-ar0-reliability.mjs", {
    stdio: "inherit",
  });
  execSync("node scripts/verify-shell-viewport-diagnostics.mjs", { stdio: "inherit" });
  execSync("node scripts/verify-cpf1-motor-faz0.mjs", { stdio: "inherit" });
} else {
  console.log("[test] no package tests yet — infrastructure smoke OK");
}
process.exit(0);
