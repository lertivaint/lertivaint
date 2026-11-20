#!/usr/bin/env node
/**
 * Son SHM LVOS dosyasında boş (siyah/beyaz) çerçeve oranı kapısı.
 */
import { readFileSync } from "node:fs";
import { smokeFieldFromText, shrinkOsrBase64InText } from "./bundled-smoke-chain-nav-from-out.mjs";

function blankRatioBgra(bgra, width, height) {
  const pixels = width * height;
  if (!pixels || bgra.length < pixels * 4) {
    return 1;
  }
  const step = pixels > 40_000 ? 16 : 1;
  let blank = 0;
  let sampled = 0;
  for (let i = 0; i < pixels; i += step) {
    const s = i * 4;
    const b = bgra[s];
    const g = bgra[s + 1];
    const r = bgra[s + 2];
    const a = bgra[s + 3];
    sampled += 1;
    if (a < 8 || (r < 12 && g < 12 && b < 12)) {
      blank += 1;
    }
  }
  return blank / sampled;
}

const path = process.argv[2];
if (!path) {
  process.exit(2);
}
const text = shrinkOsrBase64InText(readFileSync(path, "utf8"));
const shmPath = smokeFieldFromText(text, "osr_full_shm_path");
if (!shmPath) {
  process.stdout.write("0");
  process.exit(0);
}
let data;
try {
  data = readFileSync(String(shmPath));
} catch {
  process.stdout.write("0");
  process.exit(1);
}
if (data.length < 13 || data.slice(0, 4).toString("ascii") !== "LVOS") {
  process.stdout.write("0");
  process.exit(1);
}
const w = data.readUInt32LE(5);
const h = data.readUInt32LE(9);
const bgra = data.subarray(13);
const maxBlank = Number(process.env.LERTIVAINT_OSR_BLANK_RATIO_MAX || 0.92);
const ratio = blankRatioBgra(bgra, w, h);
const ok = w >= 400 && h >= 300 && ratio <= maxBlank;
process.stdout.write(ok ? "1" : "0");
process.exit(ok ? 0 : 1);