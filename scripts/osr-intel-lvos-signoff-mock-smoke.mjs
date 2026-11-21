#!/usr/bin/env node
/** CPF-2R-4 — Intel CPU-OSR: LVOS disk = görünen piksel (mock). */
import { writeFileSync, mkdtempSync, readFileSync } from "node:fs";
import { execFileSync } from "node:child_process";
import { tmpdir } from "node:os";
import { join, resolve, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const fixture = JSON.parse(
  readFileSync(join(root, "testdata/osr/cpf2-osr-intel-lvos-signoff-fixture.json"), "utf8"),
);
if (fixture.contract !== "cpf2-osr-intel-lvos-v1") {
  console.error("osr-intel-lvos-signoff-mock-smoke: FAIL contract");
  process.exit(1);
}

const matrixSh = readFileSync(join(root, "scripts/mac-explorer-osr-parity-matrix.sh"), "utf8");
if (!matrixSh.includes(fixture.matrix_profile)) {
  console.error("osr-intel-lvos-signoff-mock-smoke: FAIL matrix profile");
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

const logDir = mkdtempSync(join(tmpdir(), "cpf2-intel-lvos-"));
const fw = 1200;
const fh = 598;
const lvosPath = join(logDir, "intel-tab-1.bgra");
writeFileSync(lvosPath, packLvos(fw, fh));
process.env.LERTIVAINT_OSR_SHM_DIR = logDir;
process.env.LERTIVAINT_BUNDLED_SMOKE_STARTED_MS = String(Date.now() - 1000);

const logPath = join(logDir, "intel-lvos.log");
writeFileSync(
  logPath,
  `${JSON.stringify({
    version: 1,
    from: "renderer",
    payload: {
      type: "navigation_committed",
      paint_backend: "cef-embed:/tmp/shim.dylib",
      frame_width: fw,
      frame_height: fh,
      osr_byte_len: fw * fh * 4,
      osr_full_shm_path: lvosPath,
      osr_view_width_dip: 1280,
      osr_view_height_dip: 720,
      osr_device_scale: 2,
    },
  })}\n`,
);

for (const [script, label] of [
  ["bundled-lvos-chain-assert.mjs", "lvos"],
  ["bundled-dpr-viewport-assert.mjs", "dpr"],
  ["bundled-osr-blank-frame-assert.mjs", "blank"],
]) {
  try {
    execFileSync("node", [join(root, "scripts", script), logPath], {
      stdio: "pipe",
      env: process.env,
    });
  } catch {
    console.error(`osr-intel-lvos-signoff-mock-smoke: FAIL ${label}`);
    process.exit(1);
  }
}

console.log(`osr-intel-lvos-signoff-mock-smoke: contract=${fixture.contract}`);
console.log(`matrix_profile=${fixture.matrix_profile}`);
console.log(`lvos=${fw}x${fh}`);
console.log("osr-intel-lvos-signoff-mock-smoke: ok");