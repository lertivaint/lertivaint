#!/usr/bin/env node
/** Mock IPC navigate for mac-explorer-bundled-renderer-smoke (bash 3.2 safe — no shell heredoc). */
import { spawn } from "node:child_process";

const bin = process.env.RENDERER_BIN;
const nav = process.env.MOCK_NAV_LINE;
const cwd =
  process.env.LERTIVAINT_CEF_ROOT || process.env.LERTIVAINT_MACOS_CEF_STAGE_DIR;

function shrinkOsrBase64InText(text) {
  return String(text).replace(
    /"osr_preview_bgra_base64"\s*:\s*"[^"]*"/g,
    '"osr_preview_bgra_base64":""',
  );
}

const child = spawn(bin, [], {
  env: process.env,
  cwd: cwd || undefined,
  stdio: ["pipe", "pipe", "pipe"],
});
let out = "";
let err = "";
child.stdout.on("data", (c) => {
  out += c;
});
child.stderr.on("data", (c) => {
  err += c;
});
child.stdin.write(`${nav}\n`);
child.stdin.end();
child.on("close", (code) => {
  process.stdout.write(shrinkOsrBase64InText(out));
  if (!out.includes("navigation_committed") && err.trim()) {
    process.stdout.write("--- mock stderr ---\n");
    process.stdout.write(err);
  }
  const ok = out.includes("navigation_committed");
  process.exit(ok ? 0 : code === 0 ? 1 : code ?? 1);
});