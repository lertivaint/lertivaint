#!/usr/bin/env node
/**
 * Parse bundled-renderer-smoke navigation_committed JSON (huge base64 lines OK).
 */
import { readFileSync } from "node:fs";

function blankRatio(bgra) {
  const pixels = Math.floor(bgra.length / 4);
  if (!pixels) return 1;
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
    if (a < 8 || (r < 12 && g < 12 && b < 12)) blank += 1;
  }
  return sampled ? blank / sampled : 1;
}

function extractPayload(text) {
  const lines = text.split("\n");
  const jsonLine = lines.find(
    (l) => l.trim().startsWith('{"version":') && l.includes('"navigation_committed"'),
  );
  if (!jsonLine) {
    return null;
  }
  try {
    return JSON.parse(jsonLine.trim()).payload;
  } catch {
    return null;
  }
}

function extractFieldsByRegex(text) {
  const pick = (key) => {
    const m = text.match(new RegExp(`"${key}"\\s*:\\s*("([^"\\\\]|\\\\.)*"|null|[0-9.]+)`));
    if (!m) return undefined;
    const raw = m[1];
    if (raw === "null") return null;
    if (raw.startsWith('"')) {
      try {
        return JSON.parse(raw);
      } catch {
        return raw.slice(1, -1);
      }
    }
    return Number(raw);
  };
  return {
    url: pick("url"),
    paint_backend: pick("paint_backend"),
    frame_width: pick("frame_width"),
    frame_height: pick("frame_height"),
    osr_preview_width: pick("osr_preview_width"),
    osr_preview_height: pick("osr_preview_height"),
    osr_full_shm_path: pick("osr_full_shm_path"),
    osr_byte_len: pick("osr_byte_len"),
    osr_preview_bgra_base64: (() => {
      const start = text.indexOf('"osr_preview_bgra_base64":"');
      if (start < 0) return "";
      const from = start + '"osr_preview_bgra_base64":"'.length;
      const end = text.indexOf('","osr_full_shm_path"', from);
      if (end < 0) {
        const end2 = text.indexOf('","osr_full_fd_sent"', from);
        if (end2 < 0) return "";
        return text.slice(from, end2);
      }
      return text.slice(from, end);
    })(),
  };
}

const input = process.argv[2]
  ? readFileSync(process.argv[2], "utf8")
  : readFileSync(0, "utf8");

let p = extractPayload(input);
if (!p) {
  p = extractFieldsByRegex(input);
}
if (!p || !p.paint_backend) {
  console.log(JSON.stringify({ ok: false, error: "navigation_committed not found" }, null, 2));
  process.exit(1);
}

let previewBlank = null;
let previewBytes = 0;
let previewSample = "";
if (p.osr_preview_bgra_base64) {
  const b64 = p.osr_preview_bgra_base64;
  previewSample = b64.slice(0, 24);
  try {
    const raw = Buffer.from(b64, "base64");
    previewBytes = raw.length;
    previewBlank = blankRatio(raw);
  } catch (e) {
    previewBlank = null;
    previewSample = `decode_err:${e.message}`;
  }
}

const report = {
  ok: true,
  url: p.url,
  paint_backend: p.paint_backend,
  frame_width: p.frame_width,
  frame_height: p.frame_height,
  osr_byte_len: p.osr_byte_len,
  osr_preview_width: p.osr_preview_width,
  osr_preview_height: p.osr_preview_height,
  osr_preview_b64_prefix: previewSample,
  osr_preview_byte_len: previewBytes,
  osr_preview_blank_ratio: previewBlank,
  osr_full_shm_path: p.osr_full_shm_path ?? null,
};

console.log(JSON.stringify(report, null, 2));
if (previewBlank != null && previewBlank > 0.92) {
  console.log("NOT: preview blank_ratio>0.92 — canlı UI LVOS read ile boyar (0.0.33-osr-tauri-shm).");
}
process.exit(0);