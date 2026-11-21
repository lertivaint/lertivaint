#!/usr/bin/env node
/** CPF-2R-6 — çoklu sekme LVOS (mock). */
import { writeFileSync, mkdtempSync, readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import {
  cpf2OsrMultiTabLvosOk,
  cpf1MotorMultiTabNavOk,
} from "./bundled-smoke-chain-nav-from-out.mjs";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf2-osr-multi-tab-lvos-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-multi-tab-lvos-v1") {
  console.error("osr-multi-tab-lvos-mock-smoke: FAIL contract");
  process.exit(1);
}

function packLvos(w, h) {
  const header = Buffer.alloc(13);
  header.write("LVOS", 0, 4, "ascii");
  header.writeUInt8(1, 4);
  header.writeUInt32LE(w, 5);
  header.writeUInt32LE(h, 9);
  return Buffer.concat([header, Buffer.alloc(w * h * 4, 0xcc)]);
}

const logDir = mkdtempSync(join(tmpdir(), "cpf2-multi-tab-lvos-"));
process.env.LERTIVAINT_OSR_SHM_DIR = logDir;
process.env.LERTIVAINT_BUNDLED_SMOKE_STARTED_MS = String(Date.now() - 1000);

const tabs = [
  { id: 1, w: 2560, h: 1440, url: "https://example.com/" },
  { id: 2, w: 1200, h: 598, url: "https://httpbin.org/html" },
];
const lines = [];
for (const t of tabs) {
  const lvosPath = join(logDir, `lertivaint-osr-${t.id}.bgra`);
  writeFileSync(lvosPath, packLvos(t.w, t.h));
  lines.push(
    JSON.stringify({
      version: 1,
      from: "renderer",
      payload: {
        type: "navigation_committed",
        tab_id: t.id,
        url: t.url,
        paint_backend: "cef-embed:/tmp/shim.dylib",
        frame_width: t.w,
        frame_height: t.h,
        osr_byte_len: t.w * t.h * 4,
        osr_full_shm_path: lvosPath,
      },
    }),
  );
}

const logPath = join(logDir, "multi-tab.log");
const logText = `${lines.join("\n")}\n`;
writeFileSync(logPath, logText);

if (!cpf1MotorMultiTabNavOk(logText, fixture.tab_ids) || !cpf2OsrMultiTabLvosOk(logText, fixture.tab_ids)) {
  console.error("osr-multi-tab-lvos-mock-smoke: FAIL chain");
  process.exit(1);
}

try {
  execFileSync("node", [join(root, "scripts/bundled-multi-tab-lvos-assert.mjs"), logPath], {
    stdio: "pipe",
    env: process.env,
  });
} catch {
  console.error("osr-multi-tab-lvos-mock-smoke: FAIL assert script");
  process.exit(1);
}

console.log(`osr-multi-tab-lvos-mock-smoke: contract=${fixture.contract}`);
console.log(`motor=${fixture.motor_contract} tabs=${fixture.tab_ids.join(",")}`);
console.log("osr-multi-tab-lvos-mock-smoke: ok");