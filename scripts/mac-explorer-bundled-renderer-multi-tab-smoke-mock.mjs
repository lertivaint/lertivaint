#!/usr/bin/env node
/** CPF-1R-4 — mock IPC: iki sekme navigate (bash 3.2 güvenli). */
import { spawn } from "node:child_process";
import { cpf1MotorMultiTabNavOk } from "./bundled-smoke-chain-nav-from-out.mjs";

const bin = process.env.RENDERER_BIN;
const cwd =
  process.env.LERTIVAINT_CEF_ROOT || process.env.LERTIVAINT_MACOS_CEF_STAGE_DIR;
const url1 = process.env.CPF1_TAB1_URL || "https://example.com/";
const url2 = process.env.CPF1_TAB2_URL || "https://httpbin.org/html";

function navLine(tabId, url) {
  return JSON.stringify({
    version: 1,
    from: "browser",
    payload: {
      type: "navigate",
      tab_id: tabId,
      url,
      view_width_dip: +(process.env.LERTIVAINT_OSR_VIEW_WIDTH || 1280),
      view_height_dip: +(process.env.LERTIVAINT_OSR_VIEW_HEIGHT || 720),
      device_scale: +(process.env.LERTIVAINT_OSR_DEVICE_SCALE || 2),
    },
  });
}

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
child.stdin.write(`${navLine(1, url1)}\n`);
child.stdin.write(`${navLine(2, url2)}\n`);
child.stdin.end();
child.on("close", (code) => {
  const shrunk = shrinkOsrBase64InText(out);
  process.stdout.write(shrunk);
  if (err.trim()) {
    process.stdout.write("--- mock stderr ---\n");
    process.stdout.write(err);
  }
  const ok = cpf1MotorMultiTabNavOk(shrunk);
  process.stdout.write(
    `\nSMOKE_META multi_tab=${ok ? "ok" : "fail"} tab1_url=${url1} tab2_url=${url2}\n`,
  );
  process.exit(ok ? 0 : code === 0 ? 4 : code ?? 1);
});