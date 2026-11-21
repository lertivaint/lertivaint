#!/usr/bin/env node
/** CPF-2R-3 — DPR / viewport stres (1x, 2x, lvos-primary). */
import { writeFileSync, mkdtempSync, readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";
import { smokeFieldFromText } from "./bundled-smoke-chain-nav-from-out.mjs";

/** Mac günlük OSR SHM dosyası mock log metriklerini ezmesin (cpf0 verify-cpf2-r3). */
process.env.LERTIVAINT_SMOKE_IGNORE_PRODUCT_SHM = "1";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf2-osr-dpr-stress-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-dpr-stress-v1") {
  console.error("osr-dpr-stress-mock-smoke: FAIL contract");
  process.exit(1);
}
if ((fixture.scenarios || []).length < fixture.min_scenarios) {
  console.error("osr-dpr-stress-mock-smoke: FAIL scenario count");
  process.exit(1);
}

function packLvos(w, h) {
  const header = Buffer.alloc(13);
  header.write("LVOS", 0, 4, "ascii");
  header.writeUInt8(1, 4);
  header.writeUInt32LE(w, 5);
  header.writeUInt32LE(h, 9);
  return Buffer.concat([header, Buffer.alloc(w * h * 4, 0xff)]);
}

function paintDims(vw, vh, scale) {
  const s = Math.min(3, Math.max(1, scale));
  return [Math.max(1, Math.round(vw * s)), Math.max(1, Math.round(vh * s))];
}

const logDir = mkdtempSync(join(tmpdir(), "cpf2-dpr-stress-"));
let passed = 0;

for (const sc of fixture.scenarios) {
  const scale = Number(sc.osr_device_scale);
  const vw = Number(sc.osr_view_width_dip);
  const vh = Number(sc.osr_view_height_dip);
  let [fw, fh] = paintDims(vw, vh, scale);
  let shmPath = "";

  if (sc.lvos_w && sc.lvos_h) {
    fw = sc.lvos_w;
    fh = sc.lvos_h;
    shmPath = join(logDir, `${sc.id}.bgra`);
    writeFileSync(shmPath, packLvos(fw, fh));
    process.env.LERTIVAINT_OSR_SHM_DIR = logDir;
    process.env.LERTIVAINT_BUNDLED_SMOKE_STARTED_MS = String(Date.now() - 1000);
  }

  const payload = {
    type: "navigation_committed",
    paint_backend: "cef-embed:/tmp/shim.dylib",
    frame_width: fw,
    frame_height: fh,
    osr_byte_len: fw * fh * 4,
    osr_view_width_dip: vw,
    osr_view_height_dip: vh,
    osr_device_scale: scale,
  };
  if (shmPath) {
    payload.osr_full_shm_path = shmPath;
    payload.frame_width = Math.round(vw * 2);
    payload.frame_height = Math.round(vh * 2);
    payload.osr_byte_len = payload.frame_width * payload.frame_height * 4;
  }

  const logPath = join(logDir, `${sc.id}.log`);
  writeFileSync(logPath, `${JSON.stringify({ version: 1, from: "renderer", payload })}\n`);

  const out = execFileSync("node", [join(root, "scripts/bundled-dpr-viewport-assert.mjs"), logPath], {
    encoding: "utf8",
    env: process.env,
  }).trim();

  if (out !== "1") {
    console.error(`osr-dpr-stress-mock-smoke: FAIL scenario ${sc.id}`);
    process.exit(1);
  }
  const dip = smokeFieldFromText(readFileSync(logPath, "utf8"), "osr_device_scale");
  if (Number(dip) !== scale) {
    console.error(`osr-dpr-stress-mock-smoke: FAIL scale field ${sc.id}`);
    process.exit(1);
  }
  passed += 1;
}

console.log(`osr-dpr-stress-mock-smoke: contract=${fixture.contract}`);
console.log(`scenarios=${passed}`);
console.log("osr-dpr-stress-mock-smoke: ok");