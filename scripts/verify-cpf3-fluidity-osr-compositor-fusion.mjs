#!/usr/bin/env node
/** CPF-3R-7 — OSR paint + compositor-live fused Hz. */
import fs from "node:fs";
import path from "node:path";
import { fileURLToPath } from "node:url";

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const errors = [];

const fixture = JSON.parse(
  fs.readFileSync(
    path.join(root, "testdata/osr/cpf3-fluidity-osr-compositor-fusion-v1.json"),
    "utf8",
  ),
);
if (fixture.contract !== "cpf3-fluidity-osr-compositor-fusion-v1") {
  errors.push("fixture: contract");
}
if (fixture.live_frame_ipc !== "shell_osr_fluidity_live_frame") {
  errors.push("fixture: live_frame_ipc");
}

const lib = fs.readFileSync(
  path.join(root, "apps/explorer-desktop/src-tauri/src/lib.rs"),
  "utf8",
);
for (const n of [
  "CPF3_FLUIDITY_OSR_COMPOSITOR_FUSION_CONTRACT",
  "fn shell_osr_fluidity_live_frame",
  "fused_hz_estimate",
  "live_frame_hz_estimate",
  "paint_tick_hz_estimate",
  "cpf3_fused_hz_estimate",
  "cpf3_fused_fluidity_hz_from_live_frames",
]) {
  if (!lib.includes(n)) {
    errors.push(`lib.rs: ${n}`);
  }
}

const mainJs = fs.readFileSync(path.join(root, "apps/explorer-desktop/ui/main.js"), "utf8");
for (const n of [
  "cpf3-fluidity-osr-compositor-fusion-v1",
  "cpf3-fluidity-intel-shm-live-present-v1",
  "presentOsrLiveFrameFromCachedShm",
  "startCpf3OsrLiveFrameRaf",
  "presentOsrLiveFrameFromCachedShmFast",
  "cpf3OsrShmDisplayCache",
  "invokeOsrLivePresentLoop",
  "shell_osr_fluidity_live_frame",
  "notifyOsrFluidityLiveFrame",
  "cpf3-fluidity-tab-sync-v1",
  "discardStaleOsrLayoutForTab",
]) {
  if (!mainJs.includes(n)) {
    errors.push(`main.js: ${n}`);
  }
}
if (!mainJs.match(/discardStaleOsrLayoutForTab[\s\S]{0,500}stopCpf3OsrLiveFrameRaf/)) {
  errors.push("main.js: discard stale tab stops CPF-3 live rAF");
}
if (!mainJs.match(/invokeOsrLivePresentLoop[\s\S]{0,350}renderMatchesActiveShellTab/)) {
  errors.push("main.js: live present loop rejects stale tab render");
}
if (
  !mainJs.includes("await presentOsrLiveFrameFromCachedShm()") ||
  !mainJs.match(/invokeOsrLivePresentLoop[\s\S]{0,800}presentOsrLiveFrameFromCachedShm/)
) {
  errors.push("main.js: invokeOsrLivePresentLoop must shm-present between paint_tick IPC");
}

if (errors.length) {
  console.error("verify-cpf3-fluidity-osr-compositor-fusion: FAIL");
  for (const e of errors) console.error(`  - ${e}`);
  process.exit(1);
}
console.log("verify-cpf3-fluidity-osr-compositor-fusion: ok");