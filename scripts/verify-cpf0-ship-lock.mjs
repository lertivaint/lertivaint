#!/usr/bin/env node
/**
 * CPF-0 repo kapıları: dalga sabiti, operasyon doc, golden smoke script.
 */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const libRs = path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs");
const lib = fs.readFileSync(libRs, "utf8");
const waveMatch = lib.match(
  /EXPLORER_SHELL_FIX_WAVE: &str =\s*\n?\s*"([^"]+)"/,
);
const wave = waveMatch?.[1];

const required = [
  libRs,
  path.join(root, "docs/MAC_EXPLORER_OPERATIONS.md"),
  path.join(root, "docs/CPF1_CEF_MOTOR_100.md"),
  path.join(root, "scripts/mac-explorer-golden-url-smoke.sh"),
  path.join(root, "scripts/mac-explorer-smoke-preflight.sh"),
  path.join(root, "scripts/mac-explorer-bundled-renderer-smoke-mock.mjs"),
  path.join(root, "scripts/mac-explorer-bundled-renderer-smoke-cef.mjs"),
  path.join(root, "scripts/cpf0-ship-lock-verify.sh"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-r2.mjs"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-r3.mjs"),
  path.join(root, "scripts/mac-explorer-cold-boot-bundled-smoke.sh"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-r4.mjs"),
  path.join(root, "scripts/mac-explorer-bundled-renderer-multi-tab-smoke.sh"),
  path.join(root, "testdata/cef/cpf1-motor-multi-tab-fixture.json"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-r5.mjs"),
  path.join(root, "scripts/mac-explorer-cef-big-sur-stability-smoke.sh"),
  path.join(root, "scripts/mac-explorer-preflight-big-sur-skip.sh"),
  path.join(root, "testdata/cef/cpf1-motor-big-sur-stability-fixture.json"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-r6.mjs"),
  path.join(root, "scripts/cef-motor-memory-soak-smoke.mjs"),
  path.join(root, "testdata/cef/cpf1-motor-memory-soak-fixture.json"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-r7.mjs"),
  path.join(root, "scripts/cef-motor-long-session-smoke.mjs"),
  path.join(root, "testdata/cef/cpf1-motor-long-session-fixture.json"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-r8.mjs"),
  path.join(root, "scripts/cef-motor-windows-golden-smoke.mjs"),
  path.join(root, "testdata/cef/cpf1-motor-windows-golden-fixture.json"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-r9.mjs"),
  path.join(root, "scripts/verify-b3-cef-linux-smoke.mjs"),
  path.join(root, "scripts/run-cef-linux-native-smoke.sh"),
  path.join(root, "testdata/cef/cpf1-motor-linux-golden-fixture.json"),
  path.join(root, "scripts/verify-cpf1-cef-motor-100-program-complete.mjs"),
  path.join(root, "testdata/cef/cpf1-motor-program-complete-fixture.json"),
  path.join(root, "crates/lertiva-bridge/src/cpf1_motor_signoff.rs"),
  path.join(root, "e2e/cpf1-motor-program-complete.spec.mjs"),
  path.join(root, "docs/CPF2_OSR_GPU_100.md"),
  path.join(root, "scripts/verify-cpf2-osr-100-r0.mjs"),
  path.join(root, "scripts/verify-cpf2-osr-100-r1.mjs"),
  path.join(root, "scripts/verify-cpf2-osr-100-r2.mjs"),
  path.join(root, "scripts/mac-explorer-osr-resize-ghost-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-resize-ghost-fixture.json"),
  path.join(root, "scripts/verify-cpf2-osr-100-r3.mjs"),
  path.join(root, "scripts/mac-explorer-osr-dpr-stress-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-dpr-stress-fixture.json"),
  path.join(root, "scripts/verify-cpf2-osr-100-r4.mjs"),
  path.join(root, "scripts/mac-explorer-osr-intel-lvos-signoff-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-intel-lvos-signoff-fixture.json"),
  path.join(root, "scripts/verify-cpf2-osr-100-r5.mjs"),
  path.join(root, "scripts/mac-explorer-osr-arm64-compositor-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-arm64-compositor-fixture.json"),
  path.join(root, "scripts/verify-cpf2-osr-100-r6.mjs"),
  path.join(root, "scripts/mac-explorer-osr-multi-tab-lvos-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-multi-tab-lvos-fixture.json"),
  path.join(root, "scripts/verify-cpf2-osr-100-r7.mjs"),
  path.join(root, "scripts/mac-explorer-osr-windows-beta-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-windows-beta-fixture.json"),
  path.join(root, "scripts/verify-cpf2-osr-100-r8.mjs"),
  path.join(root, "scripts/mac-explorer-osr-linux-wired-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-linux-wired-fixture.json"),
  path.join(root, "scripts/verify-cpf2-osr-100-r9.mjs"),
  path.join(root, "scripts/mac-explorer-osr-platform-roster-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-platform-roster-fixture.json"),
  path.join(root, "scripts/verify-cpf2-osr-100-program-complete.mjs"),
  path.join(root, "scripts/mac-explorer-osr-program-complete-smoke.sh"),
  path.join(root, "testdata/osr/cpf2-osr-program-complete-fixture.json"),
  path.join(root, "docs/osr-three-layer-tab-sync.md"),
  path.join(root, "scripts/mac-explorer-osr-tab-field-signoff.sh"),
  path.join(root, "scripts/mac-explorer-osr-daily-driver-signoff-chain.sh"),
  path.join(root, "scripts/mac-explorer-osr-program-signoff.sh"),
  path.join(root, "scripts/verify-mac-osr-tab-sync-signoff.mjs"),
  path.join(root, "scripts/verify-mac-osr-daily-driver-signoff-chain.mjs"),
  path.join(root, "scripts/verify-mac-osr-program-signoff.mjs"),
  path.join(root, "scripts/verify-mac-osr-ship-lock-integration.mjs"),
  path.join(root, "scripts/verify-mac-osr-intel-field-bridge.mjs"),
  path.join(root, "scripts/verify-mac-osr-runtime-probe.mjs"),
  path.join(root, "scripts/mac-explorer-field-baseline.sh"),
  path.join(root, "scripts/verify-mac-explorer-field-baseline.mjs"),
  path.join(root, "scripts/lib/explorer-shell-fix-wave.mjs"),
  path.join(root, "scripts/verify-faz1-shell-wave-pins.mjs"),
  path.join(root, "scripts/mac-explorer-faz2-tab-race-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-faz2-tab-race.mjs"),
  path.join(root, "testdata/osr/mac-explorer-faz2-tab-race-fixture.json"),
  path.join(root, "scripts/mac-explorer-madde1-three-layer-100-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-madde1-three-layer-100.mjs"),
  path.join(root, "testdata/osr/mac-explorer-madde1-three-layer-100-fixture.json"),
  path.join(root, "scripts/mac-explorer-madde2-tab-race-100-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-madde2-tab-race-100.mjs"),
  path.join(root, "testdata/osr/mac-explorer-madde2-tab-race-100-fixture.json"),
  path.join(root, "scripts/mac-explorer-madde3-fluidity-truth-100-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-madde3-fluidity-truth-100.mjs"),
  path.join(root, "testdata/osr/mac-explorer-madde3-fluidity-truth-100-fixture.json"),
  path.join(root, "scripts/mac-explorer-madde4-distribution-wave-100-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-madde4-distribution-wave-100.mjs"),
  path.join(root, "testdata/osr/mac-explorer-madde4-distribution-wave-100-fixture.json"),
  path.join(root, "scripts/mac-explorer-madde5-nav-meta-guard-100-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-madde5-nav-meta-guard-100.mjs"),
  path.join(root, "testdata/osr/mac-explorer-madde5-nav-meta-guard-100-fixture.json"),
  path.join(root, "scripts/mac-explorer-cpf1-motor-faz0-field.sh"),
  path.join(root, "scripts/verify-cpf1-motor-faz0.mjs"),
  path.join(root, "testdata/cef/cpf1-motor-faz0-fixture.json"),
  path.join(root, "docs/MAC_EXPLORER_INTEL_GAP_100.md"),
  path.join(root, "scripts/mac-explorer-faz3-ui-canvas-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-faz3-ui-canvas.mjs"),
  path.join(root, "testdata/osr/mac-explorer-faz3-ui-canvas-fixture.json"),
  path.join(root, "scripts/mac-explorer-faz4-cpf3-fluidity-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-faz4-cpf3-fluidity.mjs"),
  path.join(root, "testdata/osr/mac-explorer-faz4-cpf3-fluidity-fixture.json"),
  path.join(root, "scripts/mac-explorer-faz5-parity-dual-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-faz5-parity-dual.mjs"),
  path.join(root, "testdata/osr/mac-explorer-faz5-parity-dual-fixture.json"),
  path.join(root, "scripts/mac-explorer-faz6-cpf-parity-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-faz6-cpf-parity.mjs"),
  path.join(root, "testdata/osr/mac-explorer-faz6-cpf-parity-fixture.json"),
  path.join(root, "scripts/mac-explorer-faz7-daily-lock-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-faz7-daily-lock.mjs"),
  path.join(root, "testdata/osr/mac-explorer-faz7-daily-lock-fixture.json"),
  path.join(root, "scripts/mac-explorer-faz8-intel-autopilot-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-faz8-intel-autopilot.mjs"),
  path.join(root, "testdata/osr/mac-explorer-faz8-intel-autopilot-fixture.json"),
  path.join(root, "scripts/mac-explorer-faz9-intel-daily-ship-gate-field.sh"),
  path.join(root, "scripts/verify-mac-explorer-faz9-intel-daily-ship-gate.mjs"),
  path.join(root, "testdata/osr/mac-explorer-faz9-intel-daily-ship-gate-fixture.json"),
  path.join(root, "scripts/mac-explorer-osr-daily-driver-program-complete.sh"),
  path.join(root, "scripts/verify-mac-osr-daily-driver-program-complete.mjs"),
  path.join(root, "scripts/mac-explorer-osr-tab-sync-program-complete.sh"),
  path.join(root, "scripts/verify-mac-osr-tab-sync-program-complete.mjs"),
  path.join(root, "scripts/mac-explorer-osr-three-layer-program-signoff.sh"),
  path.join(root, "scripts/verify-mac-osr-three-layer-program-signoff.mjs"),
  path.join(root, "scripts/mac-explorer-osr-field-program-record.sh"),
  path.join(root, "scripts/verify-mac-osr-field-program-record.mjs"),
  path.join(root, "testdata/osr/mac-osr-field-program-record-fixture.json"),
  path.join(root, "scripts/verify-mac-osr-intel-paste-program-bridge.mjs"),
  path.join(root, "scripts/mac-explorer-osr-program-signoff-chain.sh"),
  path.join(root, "scripts/verify-mac-osr-program-signoff-chain.mjs"),
  path.join(root, "scripts/mac-explorer-osr-holistic-program-complete.sh"),
  path.join(root, "scripts/mac-explorer-osr-strict-three-layer-gate.sh"),
  path.join(root, "scripts/verify-mac-osr-holistic-program-complete.mjs"),
  path.join(root, "scripts/verify-mac-osr-strict-three-layer-gate.mjs"),
  path.join(root, "scripts/mac-explorer-osr-repo-program-closure.sh"),
  path.join(root, "scripts/verify-mac-osr-repo-program-closure.mjs"),
  path.join(root, "scripts/verify-shell-chrome-program-repo.mjs"),
  path.join(root, "scripts/mac-explorer-pre-ship-program-closure.sh"),
  path.join(root, "scripts/verify-mac-explorer-pre-ship-program-closure.mjs"),
  path.join(root, "scripts/verify-mac-osr-deferred-plan-queue.mjs"),
  path.join(root, "scripts/verify-mac-osr-renderer-mutex-scope.mjs"),
  path.join(root, "scripts/verify-mac-explorer-gui-osr-e2e-ci.mjs"),
  path.join(root, "scripts/verify-mac-osr-nav-ipc-recovery.mjs"),
  path.join(root, "scripts/verify-mac-osr-daily-driver-holistic-wave.mjs"),
  path.join(root, "testdata/osr/mac-osr-tab-sync-signoff.json"),
  path.join(root, "testdata/osr/mac-osr-program-signoff-fixture.json"),
  path.join(root, "crates/lertiva-bridge/src/cpf2_osr_signoff.rs"),
  path.join(root, "scripts/verify-cpf3-fluidity-100-r0.mjs"),
  path.join(root, "scripts/mac-explorer-osr-fluidity-hz-jank-smoke.sh"),
  path.join(root, "testdata/osr/cpf3-fluidity-hz-jank-fixture.json"),
  path.join(root, "docs/CPF3_FLUIDITY_100.md"),
  path.join(root, "scripts/verify-cpf3-fluidity-100-r1.mjs"),
  path.join(root, "scripts/verify-cpf3-fluidity-paint-coalesce.mjs"),
  path.join(root, "testdata/osr/cpf3-fluidity-paint-coalesce-fixture.json"),
  path.join(root, "scripts/verify-cpf3-fluidity-100-r2.mjs"),
  path.join(root, "scripts/verify-cpf3-fluidity-scroll-jank.mjs"),
  path.join(root, "scripts/mac-explorer-osr-scroll-jank-smoke.sh"),
  path.join(root, "testdata/osr/cpf3-fluidity-scroll-jank-fixture.json"),
  path.join(root, "scripts/verify-cpf3-fluidity-100-r3.mjs"),
  path.join(root, "scripts/verify-cpf3-fluidity-arm64-present.mjs"),
  path.join(root, "scripts/mac-explorer-osr-arm64-fluidity-present-smoke.sh"),
  path.join(root, "testdata/osr/cpf3-fluidity-arm64-present-fixture.json"),
  path.join(root, "scripts/verify-cpf3-fluidity-100-program-complete.mjs"),
  path.join(root, "scripts/mac-explorer-osr-fluidity-program-complete-smoke.sh"),
  path.join(root, "testdata/osr/cpf3-fluidity-program-complete-fixture.json"),
  path.join(root, "crates/lertiva-bridge/src/cpf3_fluidity_signoff.rs"),
];

const errors = [];
for (const p of required) {
  if (!fs.existsSync(p)) {
    errors.push(`missing ${path.relative(root, p)}`);
  }
}

if (!wave) {
  errors.push("EXPLORER_SHELL_FIX_WAVE not found in lib.rs");
}
if (!lib.includes("clear_persisted_osr_on_cef_boot")) {
  errors.push("clear_persisted_osr_on_cef_boot missing in lib.rs");
}

const host = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/host.rs"),
  "utf8",
);
if (!host.includes("CEF_COLD_NAV_ATTEMPTS")) {
  errors.push("CEF_COLD_NAV_ATTEMPTS retry missing in host.rs");
}

const goldenUrl = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-golden-url-smoke.sh"),
  "utf8",
);
if (!goldenUrl.includes("mac-explorer-smoke-preflight.sh")) {
  errors.push("golden-url-smoke: missing smoke preflight");
}
const bundledSmoke = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-bundled-renderer-smoke.sh"),
  "utf8",
);
if (!bundledSmoke.includes("mac-explorer-smoke-preflight.sh")) {
  errors.push("bundled-renderer-smoke: missing smoke preflight");
}
const shipLock = fs.readFileSync(
  path.join(root, "scripts/cpf0-ship-lock-verify.sh"),
  "utf8",
);
if (!shipLock.includes("verify-shell-cursor-operator-matrix.mjs")) {
  errors.push("cpf0-ship-lock-verify.sh: missing verify-shell-cursor-operator-matrix.mjs");
}
const libRecovery = fs.readFileSync(libRs, "utf8");
if (!libRecovery.includes("cold-restart-2")) {
  errors.push("lib.rs: navigate cold-restart-2 missing");
}
if (!libRecovery.includes("cef-user-data-recover")) {
  errors.push("lib.rs: cef-user-data-recover missing");
}
const resetSh = fs.readFileSync(
  path.join(root, "scripts/mac-explorer-reset-shell-state.sh"),
  "utf8",
);
if (!resetSh.includes("LERTIVAINT_RESET_CEF")) {
  errors.push("mac-explorer-reset-shell-state.sh: LERTIVAINT_RESET_CEF missing");
}
if (libRecovery.includes("lertiva_bridge::macos_cef_bundle::")) {
  errors.push("lib.rs: macos_cef_bundle is private — use lertiva_bridge public re-exports");
}
const bridgeLib = fs.readFileSync(
  path.join(root, "crates/lertiva-bridge/src/lib.rs"),
  "utf8",
);
if (!bridgeLib.includes("resolve_macos_cef_bundle_root")) {
  errors.push("lertiva-bridge: resolve_macos_cef_bundle_root re-export missing");
}

if (errors.length) {
  console.error("verify-cpf0-ship-lock: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf0-ship-lock: ok");